//! ==========================================================================
//! KELORIN / Runtime
//!
//! File     : compiler/rust/runtime.rs
//! Purpose  : Execute checked instructions with arena IDs instead of raw
//!            pointers.
//! Scope    : Independent, general-purpose Kelorin development.
//! Maintain : cyclic language values contain IDs, so teardown is
//!            nonrecursive.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::*;
use std::{
    collections::HashMap,
    io::{self, Write},
    rc::Rc,
};
#[derive(Clone, Debug)]
pub enum Value {
    Unit,
    Int(i64),
    Bool(bool),
    Text(Rc<str>),
    Function(usize),
    Builtin(usize),
    Module(usize),
    List(usize),
    Map(usize),
    Bytes(Rc<[u8]>),
    Result(usize),
}
impl Value {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Int(_) => "integer",
            Self::Bool(_) => "boolean",
            Self::Text(_) => "text",
            Self::Function(_) | Self::Builtin(_) => "function",
            Self::Module(_) => "module",
            Self::List(_) => "list",
            Self::Map(_) => "map",
            Self::Bytes(_) => "bytes",
            Self::Result(_) => "result",
        }
    }
}
pub const BUILTINS: [(&str, usize); 47] = [
    ("print", 1),
    ("length", 1),
    ("type_of", 1),
    ("assert", 1),
    ("list_append", 2),
    ("list_pop", 1),
    ("list_set", 3),
    ("map", 0),
    ("map_set", 3),
    ("map_get", 2),
    ("map_has", 2),
    ("map_remove", 2),
    ("map_keys", 1),
    ("text_slice", 3),
    ("text_contains", 2),
    ("text_split", 2),
    ("text_join", 2),
    ("result_ok", 1),
    ("result_error", 2),
    ("result_is_ok", 1),
    ("result_value", 1),
    ("result_code", 1),
    ("result_message", 1),
    ("bytes", 1),
    ("bytes_from_text", 1),
    ("bytes_to_text", 1),
    ("bytes_to_list", 1),
    ("bytes_slice", 3),
    ("file_read_bytes", 1),
    ("file_read_text", 1),
    ("file_write_bytes", 2),
    ("file_write_text", 2),
    ("process_arguments", 0),
    ("file_write_parts", 2),
    ("path_canonical", 1),
    ("env_get", 1),
    ("stdin_read_bytes", 1),
    ("stdout_write_bytes", 1),
    ("stderr_write_bytes", 1),
    ("clock_now_ms", 0),
    ("sleep_ms", 1),
    ("tcp_connect", 2),
    ("tcp_listen", 1),
    ("tcp_accept", 1),
    ("tcp_read", 2),
    ("tcp_write", 2),
    ("tcp_close", 1),
];
pub enum HostSocket {
    Stream(std::net::TcpStream),
    Listener(std::net::TcpListener),
}
struct Binding {
    value: Value,
    mutable: bool,
    exported: bool,
}
struct Environment {
    captured: bool,
    charged: usize,
    parent: Option<usize>,
    bindings: HashMap<String, Binding>,
}
struct Closure {
    function: usize,
    environment: usize,
}
#[derive(Default)]
pub struct OrderedMap {
    pub entries: Vec<Option<(Rc<str>, Value)>>,
    pub index: HashMap<Rc<str>, usize>,
}
pub struct ResultValue {
    pub value: Value,
    pub error: Option<(Rc<str>, Rc<str>)>,
}
pub struct Machine<'a> {
    pub program: &'a Program,
    pub current: Instruction,
    pub budget: Budget,
    stack: Vec<Value>,
    floor: usize,
    calls: usize,
    steps: usize,
    step_limit: usize,
    call_limit: usize,
    pub(crate) collection_limit: usize,
    environments: Vec<Environment>,
    closures: Vec<Closure>,
    free_environments: Vec<usize>,
    constants: Vec<Option<Rc<str>>>,
    pub(crate) arguments: Vec<String>,
    modules: Vec<Option<usize>>,
    states: Vec<u8>,
    pub lists: Vec<Vec<Value>>,
    pub maps: Vec<OrderedMap>,
    pub results: Vec<ResultValue>,
    pub sockets: Vec<Option<HostSocket>>,
}
impl<'a> Machine<'a> {
    pub fn error(&self, m: impl Into<String>) -> Diagnostic {
        let i = self.current;
        let path = &self.program.constants[self.program.modules[i.module].path];
        Diagnostic::new(path, i.line, i.column, m)
    }
    pub fn charge(&mut self, n: usize) -> Outcome<()> {
        self.budget.charge(n, &self.error(""))
    }
    pub fn text(&mut self, s: impl AsRef<str>) -> Outcome<Value> {
        let s = s.as_ref();
        if s.len() > TEXT_LIMIT {
            return Err(self.error("string length limit exceeded"));
        }
        self.charge(s.len() + 32)?;
        Ok(Value::Text(Rc::from(s)))
    }
    pub fn list(&mut self, values: Vec<Value>) -> Outcome<Value> {
        if values.len() > self.collection_limit {
            return Err(self.error("collection size limit exceeded"));
        }
        self.charge(values.len() * std::mem::size_of::<Value>() + 32)?;
        let id = self.lists.len();
        self.lists.push(values);
        Ok(Value::List(id))
    }
    pub fn result(&mut self, value: Value, error: Option<(Rc<str>, Rc<str>)>) -> Outcome<Value> {
        self.charge(96)?;
        let id = self.results.len();
        self.results.push(ResultValue { value, error });
        Ok(Value::Result(id))
    }
    pub fn operation_error(&mut self, code: &str, message: &str) -> Outcome<Value> {
        self.charge(code.len() + message.len() + 64)?;
        self.result(Value::Unit, Some((Rc::from(code), Rc::from(message))))
    }
    // Capturing a closure pins its complete ancestor chain. Other lexical
    // environments can release their bindings and reuse their arena slot.

    fn environment(&mut self, parent: Option<usize>) -> Outcome<usize> {
        self.charge(96)?;
        let value = Environment {
            captured: false,
            charged: 96,
            parent,
            bindings: HashMap::new(),
        };
        if let Some(id) = self.free_environments.pop() {
            self.environments[id] = value;
            Ok(id)
        } else {
            let id = self.environments.len();
            self.environments.push(value);
            Ok(id)
        }
    }

    fn release_environment(&mut self, id: usize) {
        let environment = &mut self.environments[id];
        if !environment.captured && environment.charged != 0 {
            self.budget.release(environment.charged);
            environment.charged = 0;
            environment.bindings = HashMap::new();
            environment.parent = None;
            self.free_environments.push(id);
        }
    }

    fn capture_environment(&mut self, mut id: usize) {
        loop {
            if self.environments[id].captured {
                break;
            }
            self.environments[id].captured = true;
            match self.environments[id].parent {
                Some(parent) => id = parent,
                None => break,
            }
        }
    }

    fn constant_text(&mut self, id: usize) -> Outcome<Value> {
        if let Some(text) = &self.constants[id] {
            return Ok(Value::Text(text.clone()));
        }
        let value = self.text(&self.program.constants[id])?;
        if let Value::Text(text) = &value {
            self.constants[id] = Some(text.clone());
        }
        Ok(value)
    }

    fn find(&self, mut env: usize, name: &str) -> Outcome<Option<usize>> {
        for _ in 0..1024 {
            if self.environments[env].bindings.contains_key(name) {
                return Ok(Some(env));
            }
            match self.environments[env].parent {
                Some(p) => env = p,
                None => return Ok(None),
            }
        }
        Err(self.error("scope depth limit exceeded"))
    }
    fn define(&mut self, env: usize, name: &str, value: Value, mutable: bool) -> Outcome<()> {
        if self.environments[env].bindings.contains_key(name) {
            return Err(self.error("name already defined in this scope"));
        }
        self.charge(name.len() + 128)?;
        self.environments[env].charged += name.len() + 128;
        self.environments[env].bindings.insert(
            name.into(),
            Binding {
                value,
                mutable,
                exported: false,
            },
        );
        Ok(())
    }
    fn pop(&mut self) -> Outcome<Value> {
        if self.stack.len() <= self.floor {
            return Err(self.error("invalid bytecode: operand stack underflow"));
        }
        self.stack
            .pop()
            .ok_or_else(|| self.error("invalid bytecode: operand stack underflow"))
    }
    fn peek(&self) -> Outcome<Value> {
        if self.stack.len() <= self.floor {
            return Err(self.error("invalid bytecode: operand stack underflow"));
        }
        self.stack
            .last()
            .cloned()
            .ok_or_else(|| self.error("invalid bytecode: operand stack underflow"))
    }
    fn push(&mut self, v: Value) -> Outcome<()> {
        if self.stack.len() == 8192 {
            return Err(self.error("operand stack limit exceeded"));
        }
        self.stack.push(v);
        Ok(())
    }
    fn boolean(&self, v: Value) -> Outcome<bool> {
        if let Value::Bool(b) = v {
            Ok(b)
        } else {
            Err(self.error("condition must be a boolean"))
        }
    }
    fn binary(&mut self, op: Op, a: Value, b: Value) -> Outcome<Value> {
        if op == Op::Eq || op == Op::Ne {
            // Built-in categories preserve the format-4 equality contract.
            let same = match (&a, &b) {
                (Value::Unit, Value::Unit) => true,
                (Value::Int(x), Value::Int(y)) => x == y,
                (Value::Bool(x), Value::Bool(y)) => x == y,
                (Value::Text(x), Value::Text(y)) => x == y,
                (Value::Bytes(x), Value::Bytes(y)) => x == y,
                (Value::Function(x), Value::Function(y))
                | (Value::List(x), Value::List(y))
                | (Value::Map(x), Value::Map(y))
                | (Value::Result(x), Value::Result(y))
                | (Value::Module(x), Value::Module(y)) => x == y,
                (Value::Builtin(x), Value::Builtin(y))
                    if builtin_group(*x) == builtin_group(*y) =>
                {
                    x == y
                }
                _ => return Err(self.error("equality operands must have the same type")),
            };
            return Ok(Value::Bool(if op == Op::Eq { same } else { !same }));
        }
        if op == Op::Add {
            if let (Value::Text(x), Value::Text(y)) = (&a, &b) {
                if x.len() + y.len() > TEXT_LIMIT {
                    return Err(self.error("string length limit exceeded"));
                }
                return self.text(format!("{x}{y}"));
            }
        }
        let (x, y) = match (a, b) {
            (Value::Int(x), Value::Int(y)) => (x, y),
            _ => return Err(self.error("operator requires integer operands")),
        };
        let value = match op {
            Op::Add => x.checked_add(y),
            Op::Sub => x.checked_sub(y),
            Op::Mul => x.checked_mul(y),
            Op::Div | Op::Mod => {
                if y == 0 {
                    return Err(self.error("division by zero"));
                }
                if op == Op::Div {
                    x.checked_div(y)
                } else {
                    x.checked_rem(y)
                }
            }
            Op::Lt => return Ok(Value::Bool(x < y)),
            Op::Le => return Ok(Value::Bool(x <= y)),
            Op::Gt => return Ok(Value::Bool(x > y)),
            Op::Ge => return Ok(Value::Bool(x >= y)),
            _ => return Err(self.error("invalid binary instruction")),
        };
        Ok(Value::Int(
            value.ok_or_else(|| self.error("integer overflow"))?,
        ))
    }
    pub(crate) fn call(&mut self, target: Value, args: &[Value]) -> Outcome<Value> {
        if let Value::Builtin(id) = target {
            let (name, arity) = BUILTINS[id];
            if args.len() != arity {
                return Err(self.error(if id == 0 {
                    "print expects 1 arguments".into()
                } else if id < 4 {
                    format!("{name} expects 1 argument, got {}", args.len())
                } else {
                    format!("{name} expects {arity} arguments, got {}", args.len())
                }));
            }
            match id {
                0 => {
                    let s = match &args[0] {
                        Value::Unit => "unit".into(),
                        Value::Int(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Text(s) => s.to_string(),
                        v => format!("<{}>", v.kind()),
                    };
                    writeln!(io::stdout().lock(), "{s}")
                        .map_err(|_| self.error("output failed"))?;
                    Ok(Value::Unit)
                }
                1 => {
                    let len = match &args[0] {
                        Value::Text(t) => t.chars().count(),
                        Value::Bytes(b) => b.len(),
                        Value::List(i) => self.lists[*i].len(),
                        Value::Map(i) => self.maps[*i].index.len(),
                        _ => return Err(self.error("length requires text, list, map, or bytes")),
                    };
                    Ok(Value::Int(len as i64))
                }
                2 => self.text(args[0].kind()),
                3 => match args[0] {
                    Value::Bool(true) => Ok(Value::Unit),
                    Value::Bool(false) => Err(self.error("assertion failed")),
                    _ => Err(self.error("assert requires a boolean")),
                },
                4..=16 => self.data_call(id, args),
                _ => self.system_call(id, args),
            }
        } else if let Value::Function(id) = target {
            let closure = &self.closures[id];
            let f = &self.program.functions[closure.function];
            if args.len() != f.parameters.len() {
                return Err(self.error(format!(
                    "function expects {} arguments, got {}",
                    f.parameters.len(),
                    args.len()
                )));
            }
            if self.calls >= self.call_limit {
                return Err(self.error("function call depth limit exceeded"));
            }
            let entry = f.entry;
            let env = self.environment(Some(closure.environment))?;
            self.calls += 1;
            let result = (|| {
                for (name, arg) in f.parameters.iter().zip(args) {
                    self.define(env, &self.program.constants[*name], arg.clone(), false)?;
                }
                self.execute(entry, env, true)
            })();
            self.calls -= 1;
            self.release_environment(env);
            result
        } else {
            Err(self.error("callee is not a function"))
        }
    }
    fn execute(&mut self, mut pc: usize, mut env: usize, in_function: bool) -> Outcome<Value> {
        let initial = env;
        let saved_floor = self.floor;
        let base = self.stack.len();
        self.floor = base;
        let result = (|| loop {
            if pc >= self.program.code.len() {
                return Err(self.error("instruction outside bytecode"));
            }
            self.steps += 1;
            if self.steps > self.step_limit {
                return Err(self.error("bootstrap instruction budget exceeded"));
            }
            let i = self.program.code[pc];
            pc += 1;
            self.current = i;
            let id = i.operand;
            match i.op {
                Op::Int => {
                    let n = self.program.constants[id]
                        .parse::<i64>()
                        .map_err(|_| self.error("invalid integer constant"))?;
                    self.push(Value::Int(n))?;
                }
                Op::Text => {
                    let t = self.constant_text(id)?;
                    self.push(t)?;
                }
                Op::True => self.push(Value::Bool(true))?,
                Op::False => self.push(Value::Bool(false))?,
                Op::Unit => self.push(Value::Unit)?,
                Op::List => {
                    if id > self.stack.len() - self.floor {
                        return Err(self.error("invalid bytecode: list operand stack underflow"));
                    }
                    let values = self.stack.split_off(self.stack.len() - id);
                    let v = self.list(values)?;
                    self.push(v)?;
                }
                Op::Index => {
                    let index = self.pop()?;
                    let value = self.pop()?;
                    let out = self.index(value, index)?;
                    self.push(out)?;
                }
                Op::Load => {
                    let name = &self.program.constants[id];
                    let e = self
                        .find(env, name)?
                        .ok_or_else(|| self.error("undefined name"))?;
                    let v = self.environments[e].bindings[name].value.clone();
                    self.push(v)?;
                }
                Op::Let | Op::Var => {
                    let v = self.pop()?;
                    self.define(env, &self.program.constants[id], v, i.op == Op::Var)?;
                }
                Op::Set => {
                    let name = &self.program.constants[id];
                    let e = self
                        .find(env, name)?
                        .ok_or_else(|| self.error("undefined name"))?;
                    if !self.environments[e].bindings[name].mutable {
                        return Err(self.error("cannot assign to immutable binding"));
                    }
                    let v = self.peek()?;
                    self.environments[e]
                        .bindings
                        .get_mut(name)
                        .expect("resolved binding")
                        .value = v;
                }
                Op::Pop => {
                    self.pop()?;
                }
                Op::Enter => env = self.environment(Some(env))?,
                Op::Leave => {
                    if env == initial {
                        return Err(self.error("invalid bytecode: scope underflow"));
                    }
                    let old = env;
                    env = self.environments[env]
                        .parent
                        .ok_or_else(|| self.error("invalid bytecode: scope underflow"))?;
                    self.release_environment(old);
                }
                Op::Neg => {
                    let v = self.pop()?;
                    let n = if let Value::Int(n) = v {
                        n
                    } else {
                        return Err(self.error("operator requires integer operands"));
                    };
                    self.push(Value::Int(
                        n.checked_neg()
                            .ok_or_else(|| self.error("integer overflow"))?,
                    ))?;
                }
                Op::Not => {
                    let v = self.pop()?;
                    let b = self.boolean(v)?;
                    self.push(Value::Bool(!b))?;
                }
                Op::Boolean => {
                    self.boolean(self.peek()?)?;
                }
                Op::Add
                | Op::Sub
                | Op::Mul
                | Op::Div
                | Op::Mod
                | Op::Eq
                | Op::Ne
                | Op::Lt
                | Op::Le
                | Op::Gt
                | Op::Ge => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let v = self.binary(i.op, a, b)?;
                    self.push(v)?;
                }
                Op::Jump => pc = id,
                Op::JumpFalse => {
                    let v = self.pop()?;
                    if !self.boolean(v)? {
                        pc = id
                    }
                }
                Op::And | Op::Or => {
                    let b = self.boolean(self.peek()?)?;
                    if (i.op == Op::And && !b) || (i.op == Op::Or && b) {
                        pc = id
                    } else {
                        self.pop()?;
                    }
                }
                Op::Function => {
                    self.capture_environment(env);
                    self.charge(32)?;
                    let c = self.closures.len();
                    self.closures.push(Closure {
                        function: id,
                        environment: env,
                    });
                    self.define(
                        env,
                        &self.program.constants[self.program.functions[id].name],
                        Value::Function(c),
                        false,
                    )?;
                }
                Op::Call => {
                    if id >= self.stack.len() - self.floor {
                        return Err(self.error("invalid bytecode: operand stack underflow"));
                    }
                    let args = self.stack.split_off(self.stack.len() - id);
                    let target = self.pop()?;
                    let out = self.call(target, &args)?;
                    self.current = i;
                    self.push(out)?;
                }
                Op::Return => {
                    if !in_function {
                        return Err(self.error("invalid bytecode: return outside function"));
                    }
                    let v = self.pop()?;
                    return Ok(v);
                }
                Op::Halt => {
                    if in_function || self.stack.len() != base || env != initial {
                        return Err(self.error("invalid bytecode: unbalanced termination"));
                    }
                    return Ok(Value::Unit);
                }
                Op::Import => {
                    self.load_module(id)?;
                    self.current = i;
                    self.push(Value::Module(id))?;
                }
                Op::Member => {
                    let v = self.pop()?;
                    let m = if let Value::Module(m) = v {
                        m
                    } else {
                        return Err(self.error("member access requires a module"));
                    };
                    let name = &self.program.constants[id];
                    let e =
                        self.modules[m].ok_or_else(|| self.error("module is not initialized"))?;
                    let b = self.environments[e]
                        .bindings
                        .get(name)
                        .filter(|b| b.exported)
                        .ok_or_else(|| {
                            self.error("module member is not exported or does not exist")
                        })?;
                    self.push(b.value.clone())?;
                }
                Op::Export => {
                    if in_function || self.modules[i.module] != Some(env) {
                        return Err(self.error("invalid bytecode: export outside module scope"));
                    }
                    let name = &self.program.constants[id];
                    let e = self
                        .find(env, name)?
                        .ok_or_else(|| self.error("cannot export an undefined name"))?;
                    self.environments[e]
                        .bindings
                        .get_mut(name)
                        .expect("resolved binding")
                        .exported = true;
                }
            }
        })();

        // Restore the caller boundary on success and failure, including early
        // returns from nested scopes. Captured environments remain available.

        while env != initial {
            let old = env;
            match self.environments[old].parent {
                Some(parent) => env = parent,
                None => break,
            }
            self.release_environment(old);
        }
        self.stack.truncate(base);
        self.floor = saved_floor;
        result
    }
    fn load_module(&mut self, m: usize) -> Outcome<usize> {
        if self.states[m] == 1 {
            return Err(self.error("cyclic module initialization"));
        }
        if self.states[m] == 2 {
            return self.modules[m].ok_or_else(|| self.error("module is not initialized"));
        }
        self.states[m] = 1;
        let global = self.environment(None)?;
        self.modules[m] = Some(global);
        for (id, (name, _)) in BUILTINS.iter().enumerate() {
            self.define(global, name, Value::Builtin(id), false)?;
        }
        self.execute(self.program.modules[m].entry, global, false)?;
        self.states[m] = 2;
        Ok(global)
    }
}
fn builtin_group(id: usize) -> usize {
    if id < 4 {
        id
    } else if id < 17 {
        4
    } else {
        5
    }
}
pub(crate) fn machine(p: &Program) -> Machine<'_> {
    Machine {
        program: p,
        current: Instruction {
            op: Op::Halt,
            operand: 0,
            line: 1,
            column: 1,
            module: 0,
        },
        budget: Budget::default(),
        stack: Vec::new(),
        floor: 0,
        calls: 0,
        steps: 0,
        step_limit: 1_000_000,
        call_limit: 128,
        collection_limit: COLLECTION_LIMIT,
        environments: Vec::new(),
        closures: Vec::new(),
        free_environments: Vec::new(),
        constants: vec![None; p.constants.len()],
        arguments: Vec::new(),
        modules: vec![None; p.modules.len()],
        states: vec![0; p.modules.len()],
        lists: Vec::new(),
        maps: Vec::new(),
        results: Vec::new(),
        sockets: Vec::new(),
    }
}

// Compiler generation uses a finite, isolated budget. Application execution
// retains the ordinary constructor and resource limits above.

pub(crate) fn compiler_machine(p: &Program) -> Machine<'_> {
    let mut value = machine(p);
    value.step_limit = 50_000_000;
    value.call_limit = 256;
    value.collection_limit = 1_048_576;
    value.budget = Budget::compiler();
    value
}

pub(crate) fn entry_function(m: &mut Machine<'_>, name: &str) -> Outcome<Value> {
    let global = m.load_module(0)?;
    m.environments[global]
        .bindings
        .get(name)
        .map(|b| b.value.clone())
        .ok_or_else(|| m.error("compiler entry function is missing"))
}

pub fn run(p: &Program) -> Outcome<()> {
    run_with_arguments(p, &[])
}

pub fn run_with_arguments(p: &Program, arguments: &[String]) -> Outcome<()> {
    let mut m = machine(p);
    if arguments.len() > 256
        || arguments.iter().any(|a| a.len() > 4096 || a.contains('\0'))
        || arguments.iter().map(String::len).sum::<usize>() > 65536
    {
        return Err(m.error("process argument limit exceeded"));
    }
    m.arguments = arguments.to_vec();
    let global = m.load_module(0)?;
    if let Some(b) = m.environments[global].bindings.get("main") {
        if let Value::Function(_) = b.value {
            let target = b.value.clone();
            m.call(target, &[])?;
        }
    }
    io::stdout().flush().map_err(|_| m.error("output failed"))?;
    Ok(())
}

#[cfg(test)]
mod memory_acceptance {
    use super::*;
    use crate::frontend::compile_bundle;

    #[test]
    fn transient_scopes_reuse_a_bounded_ledger() {
        let p = compile_bundle(&[("memory.kn", "fn main() { var i=0; while(i<2000) { let text=\"shared\"; assert(text==\"shared\"); i=i+1; } }")], "memory.kn").unwrap();
        let mut m = machine(&p);
        let main = entry_function(&mut m, "main").unwrap();
        m.budget.charge(MEMORY_LIMIT - 65536, &m.error("")).unwrap();
        m.call(main, &[]).unwrap();
        assert!(m.environments.len() < 10);
    }

    #[test]
    fn escaped_closure_retains_mutation_and_late_bindings() {
        let p = compile_bundle(&[("closure.kn", "fn factory() { var n=0; fn next() { n=n+1; return n+later; } let later=40; return next; } fn main() { let next=factory(); var i=0; while(i<100) { let temporary=i; i=i+1; } assert(next()==41); assert(next()==42); }")], "closure.kn").unwrap();
        run(&p).unwrap();
    }

    #[test]
    fn failed_calls_restore_stack_scope_and_call_boundaries() {
        let p = compile_bundle(
            &[(
                "failure.kn",
                "fn fail() { { let local=7; assert(false); } } fn valid() { return 42; }",
            )],
            "failure.kn",
        )
        .unwrap();
        let mut m = machine(&p);
        let fail = entry_function(&mut m, "fail").unwrap();
        let valid = entry_function(&mut m, "valid").unwrap();
        for _ in 0..100 {
            assert!(m.call(fail.clone(), &[]).is_err());
            assert_eq!(m.calls, 0);
            assert_eq!(m.floor, 0);
            assert!(m.stack.is_empty());
        }
        assert!(matches!(m.call(valid, &[]).unwrap(), Value::Int(42)));
        assert!(m.environments.len() < 10);
    }
}
