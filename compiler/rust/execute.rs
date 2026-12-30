//! ==========================================================================
//! KELORIN / Execute
//!
//! File     : compiler/rust/execute.rs
//! Purpose  : Decode bytecode once, then dispatch compact actions.
//! Contract : Every instruction keeps its own action, so jumps may land
//!            anywhere. A combined action also covers the instructions after
//!            it; when its fast case does not apply, it performs only its own
//!            instruction and the rest follow normally.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    program::*,
    runtime::{place, Closure, Machine, Value},
    scopes::{Place, Scopes},
};
use std::rc::Rc;

// Positions in the builtin table.
const LENGTH: usize = 1;
const LIST_APPEND: usize = 4;
const LIST_SET: usize = 6;
const MAP_HAS: usize = 10;

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Int(i64),
    Float(f64),
    Load(u32, Place),
    Declare { name: u32, mutable: bool },
    // Store and discard the stored value.
    Assign(u32, Place),
    Pop,
    // A block without declarations opens no environment.
    Skip,
    Enter,
    Leave,
    Index,
    Jump(u32),
    JumpFalse(u32),
    Call(u32),
    Return,
    Binary(Op),
    // Binary operation whose right operand is a literal or a variable.
    IntRight { op: Op, value: i32 },
    LoadRight { op: Op, name: u32, place: Place },
    // Comparison that decides the conditional jump after it.
    Branch { op: Op, target: u32 },
    IntBranch { op: Op, value: i32, target: u32 },
    Plain(Op, u32),
}

fn is_binary(op: Op) -> bool {
    matches!(op, Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Mod) || is_comparison(op)
}

fn is_comparison(op: Op) -> bool {
    matches!(op, Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge)
}

// Loaded bytecode bounds every operand to 32 bits; names are canonical IDs.
pub(crate) fn decode(program: &Program, names: &[usize], builtins: &[usize]) -> Rc<[Action]> {
    let code = &program.code;
    let scopes = Scopes::analyze(program, names, builtins);
    let expected = |pc: usize, name: u32| {
        scopes
            .as_ref()
            .map_or_else(Place::default, |s| s.place(pc, name as usize))
    };
    let elided = |pc: usize| scopes.as_ref().is_some_and(|s| s.elided(program, pc));
    let following = |pc: usize| code.get(pc).map(|i| (i.op, i.operand as u32));
    code.iter()
        .enumerate()
        .map(|(pc, i)| {
            let operand = i.operand as u32;
            let name = || names[i.operand] as u32;
            let next = following(pc + 1);
            match i.op {
                Op::Int => {
                    let Ok(value) = program.constants[i.operand].parse::<i64>() else {
                        return Action::Plain(i.op, operand);
                    };
                    match (i32::try_from(value), next, following(pc + 2)) {
                        (Ok(value), Some((op, _)), Some((Op::JumpFalse, target)))
                            if is_comparison(op) =>
                        {
                            Action::IntBranch { op, value, target }
                        }
                        (Ok(value), Some((op, _)), _) if is_binary(op) => {
                            Action::IntRight { op, value }
                        }
                        _ => Action::Int(value),
                    }
                }
                Op::Float => match parse_float(&program.constants[i.operand]) {
                    Ok(value) => Action::Float(value),
                    Err(_) => Action::Plain(i.op, operand),
                },
                Op::Load => match next {
                    Some((op, _)) if is_binary(op) => Action::LoadRight {
                        op,
                        name: name(),
                        place: expected(pc, name()),
                    },
                    _ => Action::Load(name(), expected(pc, name())),
                },
                Op::Let | Op::Var => Action::Declare {
                    name: name(),
                    mutable: i.op == Op::Var,
                },
                Op::Set => match next {
                    Some((Op::Pop, _)) => Action::Assign(name(), expected(pc, name())),
                    _ => Action::Plain(i.op, name()),
                },
                Op::Member | Op::Export => Action::Plain(i.op, name()),
                Op::Pop => Action::Pop,
                Op::Enter | Op::Leave if elided(pc) => Action::Skip,
                Op::Enter => Action::Enter,
                Op::Leave => Action::Leave,
                Op::Index => Action::Index,
                Op::Jump => Action::Jump(operand),
                Op::JumpFalse => Action::JumpFalse(operand),
                Op::Call => Action::Call(operand),
                Op::Return => Action::Return,
                op if is_binary(op) => match next {
                    Some((Op::JumpFalse, target)) if is_comparison(op) => {
                        Action::Branch { op, target }
                    }
                    _ => Action::Binary(op),
                },
                op => Action::Plain(op, operand),
            }
        })
        .collect()
}

// The fast cases return nothing when the checked path must decide the outcome.

#[inline(always)]
fn compare(op: Op, a: &Value, b: &Value) -> Option<bool> {
    fn ordered<T: PartialOrd>(op: Op, x: T, y: T) -> Option<bool> {
        Some(match op {
            Op::Eq => x == y,
            Op::Ne => x != y,
            Op::Lt => x < y,
            Op::Le => x <= y,
            Op::Gt => x > y,
            Op::Ge => x >= y,
            _ => return None,
        })
    }
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => ordered(op, *x, *y),
        (Value::Float(x), Value::Float(y)) => ordered(op, *x, *y),
        _ => None,
    }
}

#[inline(always)]
fn compute(op: Op, a: &Value, b: &Value) -> Option<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => match op {
            Op::Add => x.checked_add(*y),
            Op::Sub => x.checked_sub(*y),
            Op::Mul => x.checked_mul(*y),
            Op::Div => x.checked_div(*y),
            Op::Mod => x.checked_rem(*y),
            _ => return compare(op, a, b).map(Value::Bool),
        }
        .map(Value::Int),
        (Value::Float(x), Value::Float(y)) => {
            let value = match op {
                Op::Add => x + y,
                Op::Sub => x - y,
                Op::Mul => x * y,
                Op::Div => x / y,
                Op::Mod => x % y,
                _ => return compare(op, a, b).map(Value::Bool),
            };
            value.is_finite().then_some(Value::Float(value))
        }
        _ => None,
    }
}

/// Where a task continues: its next instruction, its active scope, and the
/// outermost scope of the running function or module.
#[derive(Clone, Copy, Default)]
pub(crate) struct Position {
    pub(crate) pc: usize,
    pub(crate) env: usize,
    pub(crate) initial: usize,
}

impl Position {
    fn paused(self, pc: usize) -> Self {
        Self { pc, ..self }
    }
}

/// What happens when the code above a frame ends.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Resume {
    // The host asked for a call or for a module, and takes over again.
    Host,
    Load(usize),
    // Kelorin code called a function or imported a module.
    Call,
    Import(usize),
    // The first function of a task returned.
    Task,
}

impl Resume {
    fn function(self) -> bool {
        matches!(self, Self::Host | Self::Call | Self::Task)
    }
}

/// One suspended caller. Calls never recurse on the host stack.
pub(crate) struct Frame {
    pub(crate) resume: Resume,
    pub(crate) position: Position,
    pub(crate) floor: usize,
}

impl Machine<'_> {
    /// Run code whose bottom frame returns to the host. A failure restores the
    /// caller boundary, including early exits from nested scopes. Captured
    /// environments remain available.
    pub(crate) fn run(&mut self, start: Position, resume: Resume) -> Outcome<Value> {
        let mut position = start;
        self.open_frame(resume, start);
        let result = self.dispatch(&mut position);
        // A failure in another task ends the program; nothing can continue.
        if result.is_err() && self.tasks.in_main() {
            while let Some((resume, caller)) = self.close_frame(position) {
                if matches!(resume, Resume::Host | Resume::Load(_)) {
                    break;
                }
                position = caller;
            }
        }
        result
    }

    #[inline(always)]
    pub(crate) fn open_frame(&mut self, resume: Resume, position: Position) {
        self.frames.push(Frame {
            resume,
            position,
            floor: self.floor,
        });
        self.floor = self.stack.len();
    }

    // Release the scopes and operands of the code that ends at this position.

    #[inline(never)]
    fn close_frame(&mut self, position: Position) -> Option<(Resume, Position)> {
        let frame = self.frames.pop()?;
        let mut env = position.env;
        while env != position.initial {
            let old = env;
            match self.environments[old].parent {
                Some(parent) => env = parent,
                None => break,
            }
            self.release_environment(old);
        }
        if frame.resume.function() {
            self.release_environment(position.initial);
            self.calls -= 1;
        }
        self.stack.truncate(self.floor);
        self.floor = frame.floor;
        Some((frame.resume, frame.position))
    }

    fn in_function(&self) -> bool {
        self.frames
            .last()
            .is_some_and(|frame| frame.resume.function())
    }

    // `position` mirrors the active scopes, but not every step inside them, so
    // that a failure or a switch can find them.

    #[inline(never)]
    fn dispatch(&mut self, position: &mut Position) -> Outcome<Value> {
        let actions = self.actions.clone();
        let Position {
            mut pc, mut env, ..
        } = *position;
        let mut base = self.floor;
        loop {
            let Some(action) = actions.get(pc) else {
                return Err(self.error("instruction outside bytecode"));
            };
            self.steps += 1;
            if self.steps > self.step_limit {
                return Err(self.error("bootstrap instruction budget exceeded"));
            }
            if self.budget.used() >= self.collect_at {
                self.collect(env);
            }
            self.at = pc;
            pc += 1;
            match *action {
                Action::Int(n) => self.push(Value::Int(n))?,
                Action::Float(n) => self.push(Value::Float(n))?,
                Action::Skip => {}
                Action::Load(name, place) => {
                    let value = self.load(env, name, place)?.clone();
                    self.push(value)?;
                }
                Action::Binary(op) => {
                    if let [.., a, b] = &mut self.stack[base..] {
                        if let Some(value) = compute(op, a, b) {
                            *a = value;
                            self.stack.pop();
                            continue;
                        }
                    }
                    self.checked_binary(op)?;
                }
                Action::IntRight { op, value } => {
                    let right = Value::Int(value.into());
                    if let Some(a) = self.stack[base..].last_mut() {
                        if let Some(value) = compute(op, a, &right) {
                            *a = value;
                            self.steps += 1;
                            pc += 1;
                            continue;
                        }
                    }
                    self.push(right)?;
                }
                Action::LoadRight { op, name, place } => {
                    let right = self.load(env, name, place)?;
                    let combined = self.stack[base..]
                        .last()
                        .and_then(|a| compute(op, a, right));
                    if let (Some(value), Some(a)) = (combined, self.stack.last_mut()) {
                        *a = value;
                        self.steps += 1;
                        pc += 1;
                        continue;
                    }
                    let right = self.load(env, name, place)?.clone();
                    self.push(right)?;
                }
                Action::Branch { op, target } => {
                    if let [.., a, b] = &self.stack[base..] {
                        if let Some(holds) = compare(op, a, b) {
                            self.stack.pop();
                            self.stack.pop();
                            self.steps += 1;
                            pc = if holds { pc + 1 } else { target as usize };
                            continue;
                        }
                    }
                    self.checked_binary(op)?;
                }
                Action::IntBranch { op, value, target } => {
                    let right = Value::Int(value.into());
                    if let Some(a) = self.stack[base..].last() {
                        if let Some(holds) = compare(op, a, &right) {
                            self.stack.pop();
                            self.steps += 2;
                            pc = if holds { pc + 2 } else { target as usize };
                            continue;
                        }
                    }
                    self.push(right)?;
                }
                Action::Declare { name, mutable } => {
                    let value = self.pop()?;
                    self.define(env, name as usize, value, mutable)?;
                }
                Action::Assign(name, place) => {
                    let (e, position) = self.assignable(env, name, place)?;
                    let value = self.pop()?;
                    self.environments[e].bindings.entries[position].1.value = value;
                    self.steps += 1;
                    pc += 1;
                }
                Action::Pop => {
                    self.pop()?;
                }
                Action::Jump(target) => pc = target as usize,
                Action::JumpFalse(target) => {
                    let value = self.pop()?;
                    if !self.boolean(value)? {
                        pc = target as usize;
                    }
                }
                Action::Enter => {
                    env = self.environment(Some(env))?;
                    position.env = env;
                }
                Action::Leave => {
                    if env == position.initial {
                        return Err(self.error("invalid bytecode: scope underflow"));
                    }
                    let old = env;
                    env = self.environments[env]
                        .parent
                        .ok_or_else(|| self.error("invalid bytecode: scope underflow"))?;
                    position.env = env;
                    self.release_environment(old);
                }
                Action::Index => {
                    if let [.., Value::List(id), Value::Int(n)] = &self.stack[base..] {
                        let found = usize::try_from(*n)
                            .ok()
                            .and_then(|n| self.lists[*id].get(n))
                            .cloned();
                        if let Some(value) = found {
                            self.stack.pop();
                            self.stack.pop();
                            self.stack.push(value);
                            continue;
                        }
                    }
                    let index = self.pop()?;
                    let value = self.pop()?;
                    let out = self.index(value, index)?;
                    self.push(out)?;
                }
                Action::Call(count) => {
                    let count = count as usize;
                    if count < self.stack.len() - base {
                        let first = self.stack.len() - count - 1;
                        if let Some(value) = self.direct(first) {
                            self.stack.truncate(first);
                            self.stack.push(value);
                            continue;
                        }
                    }
                    if count < self.stack.len() - base {
                        let first = self.stack.len() - count;
                        if let Value::Function(id) = self.stack[first - 1] {
                            let next = self.enter(id, first)?;
                            self.open_frame(Resume::Call, position.paused(pc));
                            *position = next;
                            Position { pc, env, .. } = next;
                            base = self.floor;
                            continue;
                        }
                    }
                    let out = self.call_host(count)?;
                    if self.tasks.blocked {
                        *position = position.paused(pc);
                        self.switch(position)?;
                        Position { pc, env, .. } = *position;
                        base = self.floor;
                        continue;
                    }
                    self.push(out)?;
                }
                Action::Return => {
                    if !self.in_function() {
                        return Err(self.error("invalid bytecode: return outside function"));
                    }
                    let value = self.pop()?;
                    let Some((resume, caller)) = self.close_frame(position.paused(pc)) else {
                        return Ok(value);
                    };
                    *position = caller;
                    match resume {
                        Resume::Call => {
                            self.at = caller.pc - 1;
                            self.push(value)?;
                        }
                        Resume::Task => {
                            self.finish_task(value);
                            *position = self.next_task()?;
                        }
                        _ => return Ok(value),
                    }
                    Position { pc, env, .. } = *position;
                    base = self.floor;
                }
                Action::Plain(Op::Import, id) => {
                    *position = position.paused(pc);
                    self.import(id as usize, position)?;
                    Position { pc, env, .. } = *position;
                    base = self.floor;
                }
                Action::Plain(Op::Halt, _) => {
                    if self.end_module(position)? {
                        return Ok(Value::Unit);
                    }
                    Position { pc, env, .. } = *position;
                    base = self.floor;
                }
                Action::Plain(op @ (Op::And | Op::Or), target) => {
                    let value = self.boolean(self.peek()?)?;
                    if value == (op == Op::Or) {
                        pc = target as usize;
                    } else {
                        self.pop()?;
                    }
                }
                Action::Plain(op, operand) => self.plain(op, operand as usize, env)?,
            }
        }
    }

    // Continue in the imported module when it has not run yet.

    #[inline(never)]
    fn import(&mut self, module: usize, position: &mut Position) -> Outcome<()> {
        match self.begin_module(module)? {
            Some(start) => {
                self.open_frame(Resume::Import(module), *position);
                *position = start;
                Ok(())
            }
            None => self.push(Value::Module(module)),
        }
    }

    // Continue in the importing module, or report that the host takes over.

    #[inline(never)]
    fn end_module(&mut self, position: &mut Position) -> Outcome<bool> {
        let balanced = self.stack.len() == self.floor && position.env == position.initial;
        if self.in_function() || !balanced {
            return Err(self.error("invalid bytecode: unbalanced termination"));
        }
        match self.close_frame(*position) {
            Some((Resume::Import(module), importer)) => {
                self.finish_module(module);
                *position = importer;
                self.at = importer.pc - 1;
                self.push(Value::Module(module))?;
                Ok(false)
            }
            Some((Resume::Load(module), _)) => {
                self.finish_module(module);
                Ok(true)
            }
            _ => Ok(true),
        }
    }

    // Suspend the running task and continue another one.

    #[inline(never)]
    fn switch(&mut self, position: &mut Position) -> Outcome<()> {
        self.suspend_task(*position);
        *position = self.next_task()?;
        Ok(())
    }

    // The expected slot is right for almost every access. Any other case, such
    // as a name declared later in a nearer scope, takes the complete search.

    #[inline(always)]
    fn locate(&self, env: usize, name: u32, place: Place) -> Option<(usize, usize)> {
        let mut e = env;
        for _ in 0..place.hops {
            e = self.environments[e].parent?;
        }
        let slot = usize::from(place.slot);
        match self.environments[e].bindings.entries.get(slot) {
            Some((id, _)) if *id == name as usize => Some((e, slot)),
            _ => self.find(env, name as usize),
        }
    }

    #[inline(always)]
    fn load(&self, env: usize, name: u32, place: Place) -> Outcome<&Value> {
        match self.locate(env, name, place) {
            Some((e, position)) => Ok(&self.environments[e].bindings.entries[position].1.value),
            None => Err(self.missing(env, "undefined name")),
        }
    }

    #[inline(always)]
    fn assignable(&self, env: usize, name: u32, place: Place) -> Outcome<(usize, usize)> {
        match self.locate(env, name, place) {
            Some((e, position)) if self.environments[e].bindings.entries[position].1.mutable => {
                Ok((e, position))
            }
            Some(_) => Err(self.error("cannot assign to immutable binding")),
            None => Err(self.missing(env, "undefined name")),
        }
    }

    #[inline(never)]
    fn checked_binary(&mut self, op: Op) -> Outcome<()> {
        let b = self.pop()?;
        let a = self.pop()?;
        let value = self.binary(op, a, b)?;
        self.push(value)
    }

    // Less frequent instructions stay outside the dispatch loop, which keeps
    // its frame small for deep recursion.

    #[inline(never)]
    fn plain(&mut self, op: Op, id: usize, env: usize) -> Outcome<()> {
        match op {
            Op::Int => return Err(self.error("invalid integer constant")),
            Op::Float => return Err(self.error("invalid float constant")),
            Op::Text => {
                let text = self.constant_text(id)?;
                self.push(text)?;
            }
            Op::True => self.push(Value::Bool(true))?,
            Op::False => self.push(Value::Bool(false))?,
            Op::Unit => self.push(Value::Unit)?,
            Op::List => {
                if id > self.stack.len() - self.floor {
                    return Err(self.error("invalid bytecode: list operand stack underflow"));
                }
                let values = self.stack.split_off(self.stack.len() - id);
                let list = self.list(values)?;
                self.push(list)?;
            }
            Op::Map => {
                if id > self.stack.len() - self.floor {
                    return Err(self.error("invalid bytecode: map operand stack underflow"));
                }
                let values = self.stack.split_off(self.stack.len() - id);
                let map = self.map()?;
                for pair in values.chunks_exact(2) {
                    self.data_call(8, &[map.clone(), pair[0].clone(), pair[1].clone()])?;
                }
                self.push(map)?;
            }
            Op::Set => {
                let (e, position) = self.assignable(env, id as u32, Place::default())?;
                let value = self.peek()?;
                self.environments[e].bindings.entries[position].1.value = value;
            }
            Op::Neg => {
                let value = match self.pop()? {
                    Value::Int(n) => Value::Int(
                        n.checked_neg()
                            .ok_or_else(|| self.error("integer overflow"))?,
                    ),
                    Value::Float(n) => Value::Float(-n),
                    _ => return Err(self.error("operator requires integer operands")),
                };
                self.push(value)?;
            }
            Op::Not => {
                let value = self.pop()?;
                let value = self.boolean(value)?;
                self.push(Value::Bool(!value))?;
            }
            Op::Boolean => {
                self.boolean(self.peek()?)?;
            }
            Op::Function => {
                self.capture_environment(env);
                self.charge(32)?;
                let closure = place(
                    &mut self.closures,
                    &mut self.free_closures,
                    Closure {
                        function: id,
                        environment: env,
                    },
                );
                let name = self.names[self.program.functions[id].name];
                self.define(env, name, Value::Function(closure), false)?;
            }
            Op::Member => {
                let Value::Module(module) = self.pop()? else {
                    return Err(self.error("member access requires a module"));
                };
                let e =
                    self.modules[module].ok_or_else(|| self.error("module is not initialized"))?;
                let value = self.environments[e]
                    .bindings
                    .get(id)
                    .filter(|b| b.exported)
                    .map(|b| b.value.clone())
                    .ok_or_else(|| self.error("module member is not exported or does not exist"))?;
                self.push(value)?;
            }
            Op::Export => {
                let module = self.program.code[self.at].module;
                if self.in_function() || self.modules[module] != Some(env) {
                    return Err(self.error("invalid bytecode: export outside module scope"));
                }
                let (e, position) = self
                    .find(env, id)
                    .ok_or_else(|| self.missing(env, "cannot export an undefined name"))?;
                self.environments[e].bindings.entries[position].1.exported = true;
            }
            _ => return Err(self.error("invalid instruction")),
        }
        Ok(())
    }

    // Frequent collection builtins read their operands in place. Growth, limits,
    // and every failure return nothing and use the complete implementation.

    #[inline(always)]
    fn direct(&mut self, first: usize) -> Option<Value> {
        match &self.stack[first..] {
            [Value::Builtin(LENGTH), Value::List(id)] => {
                Some(Value::Int(self.lists[*id].len() as i64))
            }
            [Value::Builtin(LIST_APPEND), Value::List(id), value] => {
                let list = &mut self.lists[*id];
                if list.len() == list.capacity() || list.len() >= self.collection_limit {
                    return None;
                }
                list.push(value.clone());
                Some(Value::Unit)
            }
            [Value::Builtin(LIST_SET), Value::List(id), Value::Int(n), value] => {
                *self.lists[*id].get_mut(usize::try_from(*n).ok()?)? = value.clone();
                Some(Value::Unit)
            }
            [Value::Builtin(MAP_HAS), Value::Map(id), Value::Text(key, _)] => {
                Some(Value::Bool(self.maps[*id].index.contains_key(key)))
            }
            _ => None,
        }
    }

    // Builtins take at most three arguments; only invalid calls pass more.

    #[inline(never)]
    fn call_host(&mut self, count: usize) -> Outcome<Value> {
        if count >= self.stack.len() - self.floor {
            return Err(self.error("invalid bytecode: operand stack underflow"));
        }
        let mut few = [Value::Unit, Value::Unit, Value::Unit];
        let many;
        let first = self.stack.len() - count;
        let arguments = if count <= few.len() {
            for (slot, value) in few.iter_mut().zip(self.stack.drain(first..)) {
                *slot = value;
            }
            &few[..count]
        } else {
            many = self.stack.split_off(first);
            &many[..]
        };
        let target = self.pop()?;
        self.call(target, arguments)
    }

    // Move arguments from the stack into the parameters of a new scope. The
    // caller opens a frame before the function runs.

    pub(crate) fn enter(&mut self, id: usize, first: usize) -> Outcome<Position> {
        let program = self.program;
        let closure = &self.closures[id];
        let parent = closure.environment;
        let function = &program.functions[closure.function];
        let count = self.stack.len() - first;
        if count != function.parameters.len() {
            return Err(self.arity(function.parameters.len(), count));
        }
        if self.calls >= self.call_limit {
            return Err(self.error("function call depth limit exceeded"));
        }
        let env = self.environment(Some(parent))?;
        self.calls += 1;
        let mut bound = Ok(());
        for (slot, name) in (first..).zip(&function.parameters) {
            let value = std::mem::replace(&mut self.stack[slot], Value::Unit);
            bound = self.define(env, self.names[*name], value, false);
            if bound.is_err() {
                break;
            }
        }
        self.stack.truncate(first - 1);
        if let Err(error) = bound {
            self.calls -= 1;
            self.release_environment(env);
            return Err(error);
        }
        Ok(Position {
            pc: function.entry,
            env,
            initial: env,
        })
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn arity(&self, expected: usize, count: usize) -> Diagnostic {
        self.error(format!(
            "function expects {expected} arguments, got {count}"
        ))
    }
}
