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

use crate::{
    execute::{decode, Action, Frame, Position, Resume},
    program::*,
    tasks::Scheduler,
    tls::{Layer, Trust},
};
use std::{
    collections::HashMap,
    io::{self, Write},
    rc::Rc,
};
#[derive(Clone, Debug, Default)]
pub enum Value {
    #[default]
    Unit,
    Int(i64),
    Float(f64),
    Bool(bool),
    // Shared text with its scalar count, so length never scans it again.
    Text(Rc<str>, u32),
    Function(usize),
    Builtin(usize),
    Module(usize),
    List(usize),
    Map(usize),
    Bytes(Rc<[u8]>),
    Result(usize),
    Task(usize),
}
impl Value {
    pub(crate) fn text(text: Rc<str>) -> Self {
        // Text limits are far below the range of the count.
        let scalars = if text.is_ascii() {
            text.len()
        } else {
            text.chars().count()
        };
        Self::Text(text, scalars as u32)
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Int(_) => "integer",
            Self::Float(_) => "float",
            Self::Bool(_) => "boolean",
            Self::Text(..) => "text",
            Self::Function(_) | Self::Builtin(_) => "function",
            Self::Module(_) => "module",
            Self::List(_) => "list",
            Self::Map(_) => "map",
            Self::Bytes(_) => "bytes",
            Self::Result(_) => "result",
            Self::Task(_) => "task",
        }
    }
}
pub const BUILTINS: [(&str, usize); 67] = [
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
    ("to_text", 1),
    ("to_integer", 1),
    ("float", 1),
    ("to_float", 1),
    ("float_truncate", 1),
    ("float_sqrt", 1),
    ("float_bits", 1),
    ("task_spawn", 2),
    ("task_join", 1),
    ("task_yield", 0),
    ("task_cancel", 1),
    ("task_current", 0),
    ("task_wait", 0),
    ("task_wake", 1),
    ("task_deadline", 1),
    ("clock_monotonic_ms", 0),
    ("tls_connect", 3),
    ("tls_identity", 3),
    ("tls_accept", 1),
    ("tls_finish", 1),
];
const SCOPE_DEPTH_LIMIT: usize = 1024;
// Released scopes keep a small binding buffer for the next scope.
const SCOPE_BUFFER_LIMIT: usize = 16;
// Larger composed text gives its buffer back instead of keeping it uncharged.
const COMPOSE_BUFFER_LIMIT: usize = 64 * 1024;
pub enum HostSocket {
    Stream(std::net::TcpStream),
    Listener(std::net::TcpListener),
}
// A closed slot is used again under a new generation, which is the upper half of
// the handle, so a handle that was closed stays invalid.
#[derive(Default)]
pub(crate) struct SocketSlot {
    pub(crate) generation: u32,
    // It ends before the socket, which it uses.
    pub(crate) layer: Layer,
    pub(crate) socket: Option<HostSocket>,
    // Operations no longer block; this happens once tasks are in use.
    pub(crate) nonblocking: bool,
}
pub(crate) struct Binding {
    pub(crate) value: Value,
    pub(crate) mutable: bool,
    pub(crate) exported: bool,
}

// Names are canonical integer IDs. Small scopes scan a short vector, larger
// ones hash, and module scopes index a dense table shared by every lookup.
#[derive(Default)]
enum ScopeIndex {
    #[default]
    Scan,
    Hashed(HashMap<usize, usize>),
    Dense(Vec<u32>),
}
#[derive(Default)]
pub(crate) struct Scope {
    pub(crate) entries: Vec<(usize, Binding)>,
    index: ScopeIndex,
}
impl Scope {
    const SCAN_LIMIT: usize = 12;
    fn dense(names: usize) -> Self {
        Self {
            entries: Vec::new(),
            index: ScopeIndex::Dense(vec![u32::MAX; names]),
        }
    }
    fn position(&self, name: usize) -> Option<usize> {
        match &self.index {
            ScopeIndex::Scan => self.entries.iter().position(|(id, _)| *id == name),
            ScopeIndex::Hashed(index) => index.get(&name).copied(),
            ScopeIndex::Dense(index) => match index[name] {
                u32::MAX => None,
                position => Some(position as usize),
            },
        }
    }
    fn insert(&mut self, name: usize, binding: Binding) {
        let position = self.entries.len();
        self.entries.push((name, binding));
        match &mut self.index {
            ScopeIndex::Scan => {
                if self.entries.len() > Self::SCAN_LIMIT {
                    self.index = ScopeIndex::Hashed(
                        self.entries
                            .iter()
                            .enumerate()
                            .map(|(position, (id, _))| (*id, position))
                            .collect(),
                    );
                }
            }
            ScopeIndex::Hashed(index) => {
                index.insert(name, position);
            }
            ScopeIndex::Dense(index) => index[name] = position as u32,
        }
    }
    fn clear(&mut self) {
        if self.entries.capacity() > SCOPE_BUFFER_LIMIT {
            *self = Self::default();
        } else {
            self.entries.clear();
            self.index = ScopeIndex::Scan;
        }
    }
    pub(crate) fn get(&self, name: usize) -> Option<&Binding> {
        self.position(name)
            .map(|position| &self.entries[position].1)
    }
    pub(crate) fn values(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(_, binding)| &binding.value)
    }
}
// A zero charge marks a released slot; active scopes always charge at least 96.
#[derive(Default)]
pub(crate) struct Environment {
    captured: bool,
    pub(crate) charged: usize,
    pub(crate) parent: Option<usize>,
    pub(crate) bindings: Scope,
}
pub(crate) struct Closure {
    pub(crate) function: usize,
    pub(crate) environment: usize,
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
    // Index of the instruction being executed, for diagnostics.
    pub(crate) at: usize,
    pub(crate) actions: Rc<[Action]>,
    pub budget: Budget,
    pub(crate) stack: Vec<Value>,
    buffer: String,
    pub(crate) floor: usize,
    pub(crate) calls: usize,
    pub(crate) steps: usize,
    pub(crate) step_limit: usize,
    pub(crate) call_limit: usize,
    pub(crate) text_limit: usize,
    pub(crate) collection_limit: usize,
    // Ledger size that triggers the next collection; usize::MAX disables it.
    pub(crate) collect_at: usize,
    #[cfg(test)]
    pub(crate) collect_always: bool,
    // Suspended callers of the running task; their scopes are not parents of
    // the active scope.
    pub(crate) frames: Vec<Frame>,
    pub(crate) tasks: Scheduler,
    pub(crate) environments: Vec<Environment>,
    pub(crate) closures: Vec<Closure>,
    pub(crate) free_environments: Vec<usize>,
    pub(crate) free_closures: Vec<usize>,
    pub(crate) free_lists: Vec<usize>,
    pub(crate) free_maps: Vec<usize>,
    pub(crate) free_results: Vec<usize>,
    pub(crate) constants: Vec<Option<Value>>,
    pub(crate) names: Vec<usize>,
    lookup: HashMap<&'a str, usize>,
    builtin_names: Vec<usize>,
    pub(crate) arguments: Vec<String>,
    pub(crate) modules: Vec<Option<usize>>,
    states: Vec<u8>,
    pub lists: Vec<Vec<Value>>,
    pub maps: Vec<OrderedMap>,
    pub results: Vec<ResultValue>,
    pub(crate) sockets: Vec<SocketSlot>,
    pub(crate) free_sockets: Vec<usize>,
    pub(crate) trust: Trust,
    // Bytes of standard input that the host library read ahead.
    pub(crate) input_ahead: usize,
}
impl<'a> Machine<'a> {
    #[cold]
    #[inline(never)]
    pub fn error(&self, m: impl Into<String>) -> Diagnostic {
        let (module, line, column) = match self.program.code.get(self.at) {
            Some(i) => (i.module, i.line, i.column),
            None => (0, 1, 1),
        };
        let path = &self.program.constants[self.program.modules[module].path];
        Diagnostic::new(path, line, column, m)
    }
    pub fn charge(&mut self, n: usize) -> Outcome<()> {
        if self.budget.reserve(n) {
            Ok(())
        } else {
            Err(self.error(MEMORY_LIMIT_MESSAGE))
        }
    }
    pub fn text(&mut self, s: impl AsRef<str>) -> Outcome<Value> {
        let s = s.as_ref();
        if s.len() > self.text_limit {
            return Err(self.error("string length limit exceeded"));
        }
        self.charge(s.len() + 32)?;
        Ok(Value::text(Rc::from(s)))
    }
    // Build short-lived text in one reused buffer before sharing it.

    pub(crate) fn compose(&mut self, write: impl FnOnce(&mut String)) -> Outcome<Value> {
        let mut buffer = std::mem::take(&mut self.buffer);
        buffer.clear();
        write(&mut buffer);
        let value = self.text(&buffer);
        if buffer.capacity() <= COMPOSE_BUFFER_LIMIT {
            self.buffer = buffer;
        }
        value
    }
    pub fn list(&mut self, values: Vec<Value>) -> Outcome<Value> {
        if values.len() > self.collection_limit {
            return Err(self.error("collection size limit exceeded"));
        }
        self.charge(values.len() * std::mem::size_of::<Value>() + 32)?;
        let id = place(&mut self.lists, &mut self.free_lists, values);
        Ok(Value::List(id))
    }
    pub fn map(&mut self) -> Outcome<Value> {
        self.charge(96)?;
        let id = place(&mut self.maps, &mut self.free_maps, OrderedMap::default());
        Ok(Value::Map(id))
    }
    pub fn result(&mut self, value: Value, error: Option<(Rc<str>, Rc<str>)>) -> Outcome<Value> {
        self.charge(96)?;
        let id = place(
            &mut self.results,
            &mut self.free_results,
            ResultValue { value, error },
        );
        Ok(Value::Result(id))
    }
    pub fn operation_error(&mut self, code: &str, message: &str) -> Outcome<Value> {
        self.charge(code.len() + message.len() + 64)?;
        self.result(Value::Unit, Some((Rc::from(code), Rc::from(message))))
    }
    // Capturing a closure pins its complete ancestor chain. Other lexical
    // environments can release their bindings and reuse their arena slot.

    pub(crate) fn environment(&mut self, parent: Option<usize>) -> Outcome<usize> {
        self.charge(96)?;
        if let Some(id) = self.free_environments.pop() {
            let environment = &mut self.environments[id];
            environment.charged = 96;
            environment.parent = parent;
            return Ok(id);
        }
        self.environments.push(Environment {
            captured: false,
            charged: 96,
            parent,
            bindings: Scope::default(),
        });
        Ok(self.environments.len() - 1)
    }

    pub(crate) fn release_environment(&mut self, id: usize) {
        let environment = &mut self.environments[id];
        if !environment.captured && environment.charged != 0 {
            self.budget.release(environment.charged);
            environment.charged = 0;
            environment.parent = None;
            environment.bindings.clear();
            self.free_environments.push(id);
        }
    }

    pub(crate) fn capture_environment(&mut self, mut id: usize) {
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

    pub(crate) fn constant_text(&mut self, id: usize) -> Outcome<Value> {
        if let Some(text) = &self.constants[id] {
            return Ok(text.clone());
        }
        let value = self.text(&self.program.constants[id])?;
        self.constants[id] = Some(value.clone());
        Ok(value)
    }

    #[inline(never)]
    pub(crate) fn find(&self, mut env: usize, name: usize) -> Option<(usize, usize)> {
        for _ in 0..SCOPE_DEPTH_LIMIT {
            let environment = &self.environments[env];
            if let Some(position) = environment.bindings.position(name) {
                return Some((env, position));
            }
            env = environment.parent?;
        }
        None
    }
    // Separate a name that does not exist from a chain that was not exhausted.

    #[cold]
    #[inline(never)]
    pub(crate) fn missing(&self, mut env: usize, message: &str) -> Diagnostic {
        for _ in 0..SCOPE_DEPTH_LIMIT {
            match self.environments[env].parent {
                Some(parent) => env = parent,
                None => return self.error(message),
            }
        }
        self.error("scope depth limit exceeded")
    }
    fn name_size(&self, name: usize) -> usize {
        match self.program.constants.get(name) {
            Some(text) => text.len(),
            None => 32,
        }
    }
    pub(crate) fn define(
        &mut self,
        env: usize,
        name: usize,
        value: Value,
        mutable: bool,
    ) -> Outcome<()> {
        if self.environments[env].bindings.position(name).is_some() {
            return Err(self.error("name already defined in this scope"));
        }
        let size = self.name_size(name) + 128;
        self.charge(size)?;
        let environment = &mut self.environments[env];
        environment.charged += size;
        environment.bindings.insert(
            name,
            Binding {
                value,
                mutable,
                exported: false,
            },
        );
        Ok(())
    }
    #[inline(always)]
    pub(crate) fn pop(&mut self) -> Outcome<Value> {
        if self.stack.len() <= self.floor {
            return Err(self.error("invalid bytecode: operand stack underflow"));
        }
        self.stack
            .pop()
            .ok_or_else(|| self.error("invalid bytecode: operand stack underflow"))
    }
    pub(crate) fn peek(&self) -> Outcome<Value> {
        if self.stack.len() <= self.floor {
            return Err(self.error("invalid bytecode: operand stack underflow"));
        }
        self.stack
            .last()
            .cloned()
            .ok_or_else(|| self.error("invalid bytecode: operand stack underflow"))
    }
    #[inline(always)]
    pub(crate) fn push(&mut self, v: Value) -> Outcome<()> {
        if self.stack.len() == 8192 {
            return Err(self.error("operand stack limit exceeded"));
        }
        self.stack.push(v);
        Ok(())
    }
    #[inline(always)]
    pub(crate) fn boolean(&self, v: Value) -> Outcome<bool> {
        if let Value::Bool(b) = v {
            Ok(b)
        } else {
            Err(self.error("condition must be a boolean"))
        }
    }
    pub(crate) fn binary(&mut self, op: Op, a: Value, b: Value) -> Outcome<Value> {
        if op == Op::Eq || op == Op::Ne {
            // Built-in categories preserve the format-4 equality contract.
            let same = match (&a, &b) {
                (Value::Unit, Value::Unit) => true,
                (Value::Int(x), Value::Int(y)) => x == y,
                (Value::Float(x), Value::Float(y)) => x == y,
                (Value::Bool(x), Value::Bool(y)) => x == y,
                (Value::Text(x, _), Value::Text(y, _)) => x == y,
                (Value::Bytes(x), Value::Bytes(y)) => x == y,
                (Value::Function(x), Value::Function(y))
                | (Value::List(x), Value::List(y))
                | (Value::Map(x), Value::Map(y))
                | (Value::Result(x), Value::Result(y))
                | (Value::Task(x), Value::Task(y))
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
            if let (Value::Text(x, _), Value::Text(y, _)) = (&a, &b) {
                if x.len() + y.len() > self.text_limit {
                    return Err(self.error("string length limit exceeded"));
                }
                return self.compose(|text| {
                    text.push_str(x);
                    text.push_str(y);
                });
            }
        }
        let (x, y) = match (a, b) {
            (Value::Int(x), Value::Int(y)) => (x, y),
            (Value::Float(x), Value::Float(y)) => return self.float_binary(op, x, y),
            (Value::Float(_), Value::Int(_)) | (Value::Int(_), Value::Float(_)) => {
                return Err(self.error("operator requires two integers or two floats"))
            }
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
                        Value::Float(n) => float_text(*n),
                        Value::Bool(b) => b.to_string(),
                        Value::Text(s, _) => s.to_string(),
                        v => format!("<{}>", v.kind()),
                    };
                    writeln!(io::stdout().lock(), "{s}")
                        .map_err(|_| self.error("output failed"))?;
                    Ok(Value::Unit)
                }
                1 => {
                    let len = match &args[0] {
                        Value::Text(_, scalars) => *scalars as usize,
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
                47 => self.to_text(&args[0]),
                48 => self.to_integer(&args[0]),
                49..=53 => self.float_call(id, &args[0]),
                54..=62 => self.task_call(id, args),
                63..=66 => self.tls_call(id, args),
                _ => self.system_call(id, args),
            }
        } else if let Value::Function(id) = target {
            let first = self.stack.len() + 1;
            self.stack.push(target);
            self.stack.extend_from_slice(args);
            match self.enter(id, first) {
                Ok(start) => self.run(start, Resume::Host),
                Err(error) => {
                    self.stack.truncate(first - 1);
                    Err(error)
                }
            }
        } else {
            Err(self.error("callee is not a function"))
        }
    }
    /// Prepare a module to run, or return nothing when it has already run.
    #[inline(never)]
    pub(crate) fn begin_module(&mut self, m: usize) -> Outcome<Option<Position>> {
        match self.states[m] {
            0 => {}
            1 => return Err(self.error("cyclic module initialization")),
            _ => return Ok(None),
        }
        self.states[m] = 1;
        let global = self.environment(None)?;
        self.environments[global].bindings =
            Scope::dense(self.program.constants.len() + BUILTINS.len());
        self.modules[m] = Some(global);
        for id in 0..BUILTINS.len() {
            self.define(global, self.builtin_names[id], Value::Builtin(id), false)?;
        }
        Ok(Some(Position {
            pc: self.program.modules[m].entry,
            env: global,
            initial: global,
        }))
    }
    pub(crate) fn finish_module(&mut self, m: usize) {
        self.states[m] = 2;
    }
    pub(crate) fn load_module(&mut self, m: usize) -> Outcome<usize> {
        if let Some(start) = self.begin_module(m)? {
            self.run(start, Resume::Load(m))?;
        }
        self.modules[m].ok_or_else(|| self.error("module is not initialized"))
    }
    fn global(&self, module: usize, name: &str) -> Option<Value> {
        let name = *self.lookup.get(name)?;
        self.environments[module]
            .bindings
            .get(name)
            .map(|binding| binding.value.clone())
    }
}
pub(crate) fn place<T>(arena: &mut Vec<T>, free: &mut Vec<usize>, value: T) -> usize {
    if let Some(id) = free.pop() {
        arena[id] = value;
        id
    } else {
        arena.push(value);
        arena.len() - 1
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
// Loaded bytecode may repeat a constant; equal text must share one name ID.
// Returns the lookup table, then the IDs of all constants and of all builtins.
pub(crate) fn name_ids(p: &Program) -> (HashMap<&str, usize>, Vec<usize>, Vec<usize>) {
    let mut lookup: HashMap<&str, usize> = HashMap::with_capacity(p.constants.len());
    let names = p
        .constants
        .iter()
        .enumerate()
        .map(|(id, text)| *lookup.entry(text).or_insert(id))
        .collect::<Vec<_>>();
    let builtin_names = BUILTINS
        .iter()
        .enumerate()
        .map(|(id, (name, _))| *lookup.entry(name).or_insert(p.constants.len() + id))
        .collect::<Vec<_>>();
    (lookup, names, builtin_names)
}
pub(crate) fn machine(p: &Program) -> Machine<'_> {
    let (lookup, names, builtin_names) = name_ids(p);
    Machine {
        program: p,
        at: usize::MAX,
        actions: decode(p, &names, &builtin_names),
        budget: Budget::default(),
        stack: Vec::new(),
        buffer: String::new(),
        floor: 0,
        calls: 0,
        steps: 0,
        step_limit: 1_000_000,
        call_limit: 128,
        text_limit: EMBEDDED_TEXT_LIMIT,
        collection_limit: EMBEDDED_COLLECTION_LIMIT,
        collect_at: usize::MAX,
        #[cfg(test)]
        collect_always: false,
        frames: Vec::new(),
        tasks: Scheduler::default(),
        environments: Vec::new(),
        closures: Vec::new(),
        free_environments: Vec::new(),
        free_closures: Vec::new(),
        free_lists: Vec::new(),
        free_maps: Vec::new(),
        free_results: Vec::new(),
        constants: vec![None; p.constants.len()],
        names,
        lookup,
        builtin_names,
        arguments: Vec::new(),
        modules: vec![None; p.modules.len()],
        states: vec![0; p.modules.len()],
        lists: Vec::new(),
        maps: Vec::new(),
        results: Vec::new(),
        sockets: Vec::new(),
        free_sockets: Vec::new(),
        trust: Trust::default(),
        input_ahead: 0,
    }
}

// Embedded compiler requests keep the finite, uncollected profiles above and
// below, so compilation stays deterministic. Applications run without an
// instruction ceiling and reclaim storage; hosts may impose explicit limits.

const APPLICATION_MEMORY_MIB: usize = 1024;
const APPLICATION_CALL_LIMIT: usize = 2048;

fn host_limit(name: &str) -> Result<Option<usize>, String> {
    match std::env::var(name) {
        Err(std::env::VarError::NotPresent) => Ok(None),
        Ok(text) => match text.parse::<usize>() {
            Ok(value) if value > 0 => Ok(Some(value)),
            _ => Err(format!("{name} must be a positive integer")),
        },
        Err(_) => Err(format!("{name} must be a positive integer")),
    }
}

fn application_machine(p: &Program) -> Outcome<Machine<'_>> {
    let mut m = machine(p);
    let steps = host_limit("KELORIN_STEP_LIMIT").map_err(|e| m.error(e))?;
    let memory = host_limit("KELORIN_MEMORY_LIMIT_MIB")
        .map_err(|e| m.error(e))?
        .unwrap_or(APPLICATION_MEMORY_MIB)
        .checked_mul(1024 * 1024)
        .ok_or_else(|| m.error("KELORIN_MEMORY_LIMIT_MIB is too large"))?;
    m.step_limit = steps.unwrap_or(usize::MAX);
    m.call_limit = APPLICATION_CALL_LIMIT;
    m.text_limit = APPLICATION_TEXT_LIMIT;
    m.collection_limit = APPLICATION_COLLECTION_LIMIT;
    m.budget = Budget::with_limit(memory);
    m.enable_collection();
    Ok(m)
}

pub(crate) fn compiler_machine(p: &Program) -> Machine<'_> {
    let mut value = machine(p);
    value.step_limit = 100_000_000;
    value.call_limit = 256;
    value.collection_limit = 1_048_576;
    // One module may be 64 KiB. The compiler VM must hold a slightly larger
    // probe so the lexer can reject it instead of failing during transfer.
    value.text_limit = 1_048_576;
    value.budget = Budget::compiler();
    value
}

pub(crate) fn entry_function(m: &mut Machine<'_>, name: &str) -> Outcome<Value> {
    let global = m.load_module(0)?;
    m.global(global, name)
        .ok_or_else(|| m.error("compiler entry function is missing"))
}

pub fn run(p: &Program) -> Outcome<()> {
    run_with_arguments(p, &[])
}

pub fn run_with_arguments(p: &Program, arguments: &[String]) -> Outcome<()> {
    let mut m = application_machine(p)?;
    if arguments.len() > 256
        || arguments.iter().any(|a| a.len() > 4096 || a.contains('\0'))
        || arguments.iter().map(String::len).sum::<usize>() > 65536
    {
        return Err(m.error("process argument limit exceeded"));
    }
    m.arguments = arguments.to_vec();
    let global = m.load_module(0)?;
    if let Some(target @ Value::Function(_)) = m.global(global, "main") {
        m.call(target, &[])?;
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
