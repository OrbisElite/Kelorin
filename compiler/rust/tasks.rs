//! ==========================================================================
//! KELORIN / Tasks
//!
//! File     : compiler/rust/tasks.rs
//! Purpose  : Run cooperative tasks on one thread, with timers, deadlines,
//!            cancellation, and sockets that suspend only their caller.
//! Contract : Order, outcomes, and messages match native_tasks.kn.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    execute::{Frame, Position, Resume},
    host_wait::{self, Watch},
    program::*,
    runtime::{place, HostSocket, Machine, Value},
};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    io,
    net::{SocketAddr, TcpStream},
    rc::Rc,
    sync::OnceLock,
    time::Instant,
    vec,
};

pub(crate) const TASK_CHARGE: usize = 512;
const TASK_LIMIT: usize = 10_000;
// Turns between two checks of sockets and timers while tasks stay ready.
const TURNS: usize = 64;
// Socket operations in a row that may succeed without a switch.
const STREAK: usize = 16;
const MAIN: usize = 0;

/// What a suspended task does when it continues.
pub(crate) enum Operation {
    Start {
        function: Value,
        argument: Value,
    },
    Yield,
    Sleep {
        until: i64,
    },
    Join {
        task: usize,
    },
    Wait,
    Input {
        max: usize,
    },
    Accept {
        handle: i64,
    },
    Read {
        handle: i64,
        max: usize,
    },
    Write {
        handle: i64,
        data: Rc<[u8]>,
        sent: usize,
        // An encrypted connection accepted a part that it could not send yet.
        pending: bool,
    },
    Handshake {
        handle: i64,
    },
    Finish {
        handle: i64,
    },
    Connect(Connect),
}

pub(crate) struct Connect {
    pub(crate) address: String,
    pub(crate) remaining: Option<vec::IntoIter<SocketAddr>>,
    pub(crate) stream: Option<TcpStream>,
}

impl Operation {
    /// Visit the values that must survive until the task continues.
    pub(crate) fn values(&self, visit: &mut dyn FnMut(&Value)) {
        match self {
            Self::Start { function, argument } => {
                visit(function);
                visit(argument);
            }
            Self::Join { task } => visit(&Value::Task(*task)),
            Self::Write { data, .. } => visit(&Value::Bytes(data.clone())),
            _ => {}
        }
    }
    pub(crate) fn handle(&self) -> Option<i64> {
        match self {
            Self::Accept { handle }
            | Self::Read { handle, .. }
            | Self::Write { handle, .. }
            | Self::Handshake { handle }
            | Self::Finish { handle } => Some(*handle),
            _ => None,
        }
    }
    fn uses_socket(&self) -> bool {
        self.handle().is_some() || matches!(self, Self::Connect(_))
    }
    fn watches(&self) -> bool {
        self.uses_socket() || matches!(self, Self::Input { .. })
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Ready,
    Waiting,
    Finished,
}

#[derive(Default)]
pub(crate) struct Task {
    state: State,
    // The return value, once the task has finished.
    pub(crate) value: Value,
    pub(crate) operation: Option<Operation>,
    // Execution state while suspended; the machine holds it while running.
    pub(crate) position: Position,
    pub(crate) stack: Vec<Value>,
    pub(crate) frames: Vec<Frame>,
    floor: usize,
    calls: usize,
    at: usize,
    // Position in the waiting order, and the timer that ends the wait.
    ticket: u64,
    timer: Option<i64>,
    // Whether the wait is for sending rather than receiving.
    write: bool,
    joiners: Vec<usize>,
    deadline: i64,
    cancelled: bool,
    permit: bool,
}

impl Task {
    pub(crate) fn finished(&self) -> bool {
        self.state == State::Finished
    }
}

/// The first task is the main program. It exists once tasks are in use.
#[derive(Default)]
pub(crate) struct Scheduler {
    pub(crate) list: Vec<Task>,
    pub(crate) free: Vec<usize>,
    pub(crate) current: usize,
    // The running task called an operation that has to wait.
    pub(crate) blocked: bool,
    // The direction that the last operation has to wait for.
    pub(crate) write: bool,
    unfinished: usize,
    ready: VecDeque<usize>,
    watching: BTreeMap<u64, usize>,
    timers: BTreeMap<(i64, u64), usize>,
    tickets: u64,
    turns: usize,
    streak: usize,
}

impl Scheduler {
    pub(crate) fn active(&self) -> bool {
        !self.list.is_empty()
    }
    pub(crate) fn in_main(&self) -> bool {
        self.current == MAIN
    }
    pub(crate) fn activate(&mut self) {
        if !self.active() {
            self.list.push(Task::default());
            self.unfinished = 1;
        }
    }

    // Make a waiting task ready and forget everything it waited for.

    fn wake(&mut self, id: usize) {
        let task = &mut self.list[id];
        if task.state != State::Waiting {
            return;
        }
        task.state = State::Ready;
        let ticket = task.ticket;
        if let Some(moment) = task.timer.take() {
            self.timers.remove(&(moment, ticket));
        }
        match &task.operation {
            Some(Operation::Join { task: target }) => {
                let target = *target;
                self.list[target].joiners.retain(|joiner| *joiner != id);
            }
            Some(operation) if operation.watches() => {
                self.watching.remove(&ticket);
            }
            _ => {}
        }
        self.ready.push_back(id);
    }

    /// Tasks that wait on a socket continue when another task closes it.
    pub(crate) fn socket_closed(&mut self, handle: i64) {
        let affected = |id: &usize| {
            let operation = self.list[*id].operation.as_ref();
            operation.and_then(Operation::handle) == Some(handle)
        };
        let waiting: Vec<usize> = self.watching.values().copied().filter(affected).collect();
        for id in waiting {
            self.wake(id);
        }
    }
}

/// Milliseconds since the first use, plus one: zero never names a moment.
fn monotonic() -> i64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as i64 + 1
}

impl Machine<'_> {
    #[inline(never)]
    pub(crate) fn task_call(&mut self, id: usize, args: &[Value]) -> Outcome<Value> {
        match id {
            54 => self.spawn(&args[0], &args[1]),
            55 => {
                let task = self.require_task(&args[0], "task_join requires a task")?;
                if task == self.tasks.current {
                    return Err(self.error("a task cannot wait for itself"));
                }
                self.operate(Operation::Join { task })
            }
            56 => {
                if self.tasks.active() {
                    self.operate(Operation::Yield)
                } else {
                    self.result(Value::Unit, None)
                }
            }
            57 => {
                let task = self.require_task(&args[0], "task_cancel requires a task")?;
                if self.tasks.list[task].finished() {
                    return Ok(Value::Bool(false));
                }
                self.tasks.list[task].cancelled = true;
                self.tasks.wake(task);
                Ok(Value::Bool(true))
            }
            58 => {
                self.tasks.activate();
                Ok(Value::Task(self.tasks.current))
            }
            59 => {
                self.tasks.activate();
                self.operate(Operation::Wait)
            }
            60 => {
                let id = self.require_task(&args[0], "task_wake requires a task")?;
                let task = &mut self.tasks.list[id];
                if !task.finished() {
                    task.permit = true;
                    if matches!(task.operation, Some(Operation::Wait)) {
                        self.tasks.wake(id);
                    }
                }
                Ok(Value::Unit)
            }
            61 => {
                let moment = self.require_integer(&args[0], "task deadline must be an integer")?;
                if moment < 0 {
                    return Err(self.error("task deadline must not be negative"));
                }
                if moment == 0 && !self.tasks.active() {
                    return Ok(Value::Int(0));
                }
                self.tasks.activate();
                let task = &mut self.tasks.list[self.tasks.current];
                Ok(Value::Int(std::mem::replace(&mut task.deadline, moment)))
            }
            _ => Ok(Value::Int(monotonic())),
        }
    }

    fn require_task(&self, value: &Value, message: &str) -> Outcome<usize> {
        match value {
            Value::Task(id) => Ok(*id),
            _ => Err(self.error(message)),
        }
    }

    fn spawn(&mut self, function: &Value, argument: &Value) -> Outcome<Value> {
        let Value::Function(closure) = function else {
            return Err(self.error("task_spawn requires a function"));
        };
        let expected = self.program.functions[self.closures[*closure].function]
            .parameters
            .len();
        if expected != 1 {
            return Err(self.arity(expected, 1));
        }
        self.tasks.activate();
        if self.tasks.unfinished >= TASK_LIMIT {
            return Err(self.error("task limit exceeded"));
        }
        self.charge(TASK_CHARGE)?;
        let task = Task {
            at: self.at,
            operation: Some(Operation::Start {
                function: function.clone(),
                argument: argument.clone(),
            }),
            ..Task::default()
        };
        let id = place(&mut self.tasks.list, &mut self.tasks.free, task);
        self.tasks.unfinished += 1;
        self.tasks.ready.push_back(id);
        Ok(Value::Task(id))
    }

    /// Sleep only the running task, once tasks are in use.
    pub(crate) fn sleep_task(&mut self, milliseconds: i64) -> Outcome<Value> {
        self.operate(if milliseconds == 0 {
            Operation::Yield
        } else {
            // The current millisecond has partly passed already.
            let until = monotonic() + milliseconds + 1;
            Operation::Sleep { until }
        })
    }

    /// Start an operation. The caller must check `tasks.blocked` afterwards.
    pub(crate) fn operate(&mut self, mut operation: Operation) -> Outcome<Value> {
        if !self.tasks.active() {
            return match self.perform(&mut operation)? {
                Some(value) => Ok(value),
                None => Err(self.error("a blocking operation did not complete")),
            };
        }
        if let Operation::Yield = operation {
            self.suspend_ready(operation);
            return Ok(Value::Unit);
        }
        if operation.uses_socket() {
            if self.tasks.streak >= STREAK {
                self.suspend_ready(operation);
                return Ok(Value::Unit);
            }
            self.tasks.streak += 1;
        }
        self.attempt(operation)
    }

    fn suspend_ready(&mut self, operation: Operation) {
        let current = self.tasks.current;
        self.tasks.list[current].operation = Some(operation);
        self.tasks.ready.push_back(current);
        self.tasks.blocked = true;
    }

    // Complete an operation, or register what the running task waits for.

    fn attempt(&mut self, mut operation: Operation) -> Outcome<Value> {
        let current = self.tasks.current;
        let task = &mut self.tasks.list[current];
        if std::mem::take(&mut task.cancelled) {
            return self.operation_error("cancelled", "The operation was cancelled.");
        }
        let deadline = task.deadline;
        let mut timer = (deadline != 0).then_some(deadline);
        let expired = timer.is_some_and(|moment| monotonic() >= moment);
        if expired && operation.watches() {
            return self.timed_out(&operation);
        }
        match operation {
            Operation::Yield => return self.result(Value::Unit, None),
            Operation::Join { task: target } if self.tasks.list[target].finished() => {
                let value = self.tasks.list[target].value.clone();
                return self.result(value, None);
            }
            Operation::Wait if std::mem::take(&mut self.tasks.list[current].permit) => {
                return self.result(Value::Unit, None);
            }
            Operation::Sleep { until } => {
                if monotonic() >= until && timer.map_or(true, |moment| until <= moment) {
                    return self.result(Value::Unit, None);
                }
                timer = Some(timer.map_or(until, |moment| moment.min(until)));
            }
            _ if operation.watches() => {
                if let Some(value) = self.perform(&mut operation)? {
                    return Ok(value);
                }
            }
            _ => {}
        }
        if expired {
            return self.timed_out(&operation);
        }
        let tasks = &mut self.tasks;
        tasks.tickets += 1;
        let ticket = tasks.tickets;
        let write = tasks.write;
        if let Some(moment) = timer {
            tasks.timers.insert((moment, ticket), current);
        }
        if operation.watches() {
            tasks.watching.insert(ticket, current);
        }
        if let Operation::Join { task: target } = operation {
            tasks.list[target].joiners.push(current);
        }
        let task = &mut tasks.list[current];
        task.state = State::Waiting;
        task.ticket = ticket;
        task.timer = timer;
        task.write = write;
        task.operation = Some(operation);
        tasks.blocked = true;
        Ok(Value::Unit)
    }

    fn timed_out(&mut self, operation: &Operation) -> Outcome<Value> {
        if operation.uses_socket() {
            return self.socket_error(io::ErrorKind::TimedOut.into());
        }
        self.operation_error("timed_out", "The operation timed out.")
    }

    /// Save the running task, which must have registered its operation.
    #[inline(never)]
    pub(crate) fn suspend_task(&mut self, position: Position) {
        self.tasks.blocked = false;
        let task = &mut self.tasks.list[self.tasks.current];
        task.position = position;
        task.floor = self.floor;
        task.calls = self.calls;
        task.at = self.at;
        task.stack = std::mem::take(&mut self.stack);
        task.frames = std::mem::take(&mut self.frames);
    }

    /// End the running task and wake every task that waits for its value.
    #[inline(never)]
    pub(crate) fn finish_task(&mut self, value: Value) {
        let task = &mut self.tasks.list[self.tasks.current];
        task.state = State::Finished;
        task.value = value;
        self.tasks.unfinished -= 1;
        for id in std::mem::take(&mut task.joiners) {
            self.tasks.wake(id);
        }
    }

    /// Continue the next ready task and return where it runs.
    #[inline(never)]
    pub(crate) fn next_task(&mut self) -> Outcome<Position> {
        loop {
            let id = self.choose()?;
            self.tasks.current = id;
            let task = &mut self.tasks.list[id];
            let position = task.position;
            self.floor = task.floor;
            self.calls = task.calls;
            self.at = task.at;
            self.stack = std::mem::take(&mut task.stack);
            self.frames = std::mem::take(&mut task.frames);
            match task.operation.take() {
                Some(Operation::Start { function, argument }) => {
                    return self.start_task(function, argument)
                }
                Some(operation) => {
                    let value = self.attempt(operation)?;
                    if !self.tasks.blocked {
                        self.push(value)?;
                        return Ok(position);
                    }
                    self.suspend_task(position);
                }
                None => return Err(self.error("a suspended task has no operation")),
            }
        }
    }

    fn start_task(&mut self, function: Value, argument: Value) -> Outcome<Position> {
        let Value::Function(id) = function else {
            return Err(self.error("task_spawn requires a function"));
        };
        self.stack.push(function);
        self.stack.push(argument);
        let position = self.enter(id, 1)?;
        self.open_frame(Resume::Task, position);
        Ok(position)
    }

    fn choose(&mut self) -> Outcome<usize> {
        if self.tasks.turns >= TURNS + self.tasks.watching.len() {
            self.check_events(false)?;
        }
        self.tasks.turns += 1;
        self.tasks.streak = 0;
        loop {
            if let Some(id) = self.tasks.ready.pop_front() {
                return Ok(id);
            }
            self.check_events(true)?;
        }
    }

    // Wake tasks whose socket is ready, then those whose time has come. When
    // nothing else can run, sleep in the host until the first of these events.

    fn check_events(&mut self, sleep: bool) -> Outcome<()> {
        self.tasks.turns = 0;
        let first = self.tasks.timers.keys().next().map(|(moment, _)| *moment);
        if self.tasks.watching.is_empty() && first.is_none() {
            if !sleep {
                return Ok(());
            }
            // The main program waits as well, and its position explains most.
            self.at = self.tasks.list[MAIN].at;
            return Err(self.error("deadlock: every task is waiting for another task"));
        }
        let time = match first {
            _ if !sleep => 0,
            Some(moment) => (moment - monotonic()).clamp(0, i64::from(i32::MAX)) as i32,
            None => -1,
        };
        // Tasks that use the same socket share a watch, so their number never
        // exceeds what the host allows.
        let mut watches: Vec<Watch> = Vec::with_capacity(self.tasks.watching.len());
        let mut waiting = Vec::with_capacity(self.tasks.watching.len());
        let mut shared: HashMap<i64, usize> = HashMap::new();
        for id in self.tasks.watching.values() {
            let Some(operation) = &self.tasks.list[*id].operation else {
                continue;
            };
            let write = self.tasks.list[*id].write;
            let key = match operation {
                Operation::Input { .. } => Some(-1),
                _ => operation.handle(),
            };
            let known = key.and_then(|key| shared.get(&key).copied());
            let index = known.unwrap_or(watches.len());
            if known.is_some() {
                watches[index].also(write);
            } else if let Some(watch) = self.watch(operation, write) {
                watches.push(watch);
                if let Some(key) = key {
                    shared.insert(key, index);
                }
            } else {
                continue;
            }
            waiting.push((*id, index, write));
        }
        if !watches.is_empty() || time != 0 {
            host_wait::wait(&mut watches, time)
                .map_err(|_| self.error("the host could not wait for sockets"))?;
        }
        for (id, index, write) in waiting {
            if watches[index].ready(write) {
                self.tasks.wake(id);
            }
        }
        if first.is_some() {
            let now = monotonic();
            while let Some((&(moment, _), &id)) = self.tasks.timers.iter().next() {
                if moment > now {
                    break;
                }
                self.tasks.wake(id);
            }
        }
        Ok(())
    }

    fn watch(&self, operation: &Operation, write: bool) -> Option<Watch> {
        if let Operation::Input { .. } = operation {
            return Some(Watch::input());
        }
        if let Operation::Connect(connect) = operation {
            return connect.stream.as_ref().map(|s| Watch::stream(s, write));
        }
        match self.socket(operation.handle()?).ok()? {
            HostSocket::Stream(stream) => Some(Watch::stream(stream, write)),
            HostSocket::Listener(listener) => Some(Watch::listener(listener)),
        }
    }
}
