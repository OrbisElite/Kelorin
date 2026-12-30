//! ==========================================================================
//! KELORIN / Collector
//!
//! File     : compiler/rust/collector.rs
//! Purpose  : Reclaim unreachable arena entries during application execution.
//! Contract : Runs only between instructions, when every live value is
//!            reachable from the stack, active scopes, modules, or constants.
//! Maintain : traversal uses an explicit work list, so cyclic and deeply
//!            nested values never recurse on the host stack.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    io::SOCKET_CHARGE,
    runtime::{Environment, Machine, OrderedMap, Value},
    tasks::TASK_CHARGE,
};
use std::{collections::HashSet, rc::Rc};

const FIRST_COLLECTION: usize = 4 * 1024 * 1024;
const MINIMUM_STEP: usize = 64 * 1024;

enum Node {
    Environment(usize),
    Closure(usize),
    List(usize),
    Map(usize),
    Result(usize),
    Task(usize),
}

struct Marks {
    environments: Vec<bool>,
    closures: Vec<bool>,
    lists: Vec<bool>,
    maps: Vec<bool>,
    results: Vec<bool>,
    tasks: Vec<bool>,
    // Immutable payloads are shared, so each allocation is counted once.
    payloads: HashSet<usize>,
    live: usize,
    work: Vec<Node>,
}

impl Marks {
    fn payload(&mut self, address: usize, size: usize) {
        if self.payloads.insert(address) {
            self.live += size + 32;
        }
    }
    fn text(&mut self, value: &Rc<str>) {
        self.payload(Rc::as_ptr(value) as *const u8 as usize, value.len());
    }
    fn environment(&mut self, id: usize) {
        if !std::mem::replace(&mut self.environments[id], true) {
            self.work.push(Node::Environment(id));
        }
    }
    fn task(&mut self, id: usize) {
        if !std::mem::replace(&mut self.tasks[id], true) {
            self.work.push(Node::Task(id));
        }
    }
    fn value(&mut self, value: &Value) {
        match value {
            Value::Unit
            | Value::Int(_)
            | Value::Float(_)
            | Value::Bool(_)
            | Value::Builtin(_)
            | Value::Module(_) => {}
            Value::Text(text, _) => self.text(text),
            Value::Bytes(bytes) => {
                self.payload(Rc::as_ptr(bytes) as *const u8 as usize, bytes.len())
            }
            Value::Function(id) => {
                if !std::mem::replace(&mut self.closures[*id], true) {
                    self.work.push(Node::Closure(*id));
                }
            }
            Value::List(id) => {
                if !std::mem::replace(&mut self.lists[*id], true) {
                    self.work.push(Node::List(*id));
                }
            }
            Value::Map(id) => {
                if !std::mem::replace(&mut self.maps[*id], true) {
                    self.work.push(Node::Map(*id));
                }
            }
            Value::Result(id) => {
                if !std::mem::replace(&mut self.results[*id], true) {
                    self.work.push(Node::Result(*id));
                }
            }
            Value::Task(id) => self.task(*id),
        }
    }
}

fn unmarked(marks: &[bool]) -> Vec<usize> {
    marks
        .iter()
        .enumerate()
        .filter(|(_, live)| !**live)
        .map(|(id, _)| id)
        .collect()
}

impl Machine<'_> {
    pub(crate) fn enable_collection(&mut self) {
        self.collect_at = self.next_collection(0).min(FIRST_COLLECTION);
    }

    // Double the live size between collections, but approach the ledger limit
    // in shrinking steps so reclaimable storage is found before exhaustion.
    fn next_collection(&self, live: usize) -> usize {
        let remaining = self.budget.limit().saturating_sub(live) / 2;
        let step = live.max(FIRST_COLLECTION).min(remaining);
        live.saturating_add(step.max(MINIMUM_STEP))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn collect(&mut self, active: usize) {
        let mut marks = Marks {
            environments: vec![false; self.environments.len()],
            closures: vec![false; self.closures.len()],
            lists: vec![false; self.lists.len()],
            maps: vec![false; self.maps.len()],
            results: vec![false; self.results.len()],
            tasks: vec![false; self.tasks.list.len()],
            payloads: HashSet::new(),
            live: (self.sockets.len() - self.free_sockets.len()) * SOCKET_CHARGE,
            work: Vec::new(),
        };
        marks.environment(active);
        for id in self.modules.iter().flatten() {
            marks.environment(*id);
        }
        for frame in &self.frames {
            marks.environment(frame.position.env);
        }
        // Tasks run until they end, even when nothing refers to them.
        for (id, task) in self.tasks.list.iter().enumerate() {
            if !task.finished() {
                marks.task(id);
            }
        }
        for value in &self.stack {
            marks.value(value);
        }
        for text in self.constants.iter().flatten() {
            marks.value(text);
        }
        while let Some(node) = marks.work.pop() {
            match node {
                Node::Environment(id) => {
                    let environment = &self.environments[id];
                    marks.live += environment.charged;
                    if let Some(parent) = environment.parent {
                        marks.environment(parent);
                    }
                    for value in environment.bindings.values() {
                        marks.value(value);
                    }
                }
                Node::Closure(id) => {
                    marks.live += 32;
                    marks.environment(self.closures[id].environment);
                }
                Node::List(id) => {
                    let list = &self.lists[id];
                    marks.live += list.capacity() * std::mem::size_of::<Value>() + 32;
                    for value in list {
                        marks.value(value);
                    }
                }
                Node::Map(id) => {
                    let map = &self.maps[id];
                    marks.live += 96 + (map.entries.len() - map.index.len()) * 32;
                    for (key, value) in map.entries.iter().flatten() {
                        marks.live += key.len() + 160;
                        marks.text(key);
                        marks.value(value);
                    }
                }
                Node::Task(id) => {
                    marks.live += TASK_CHARGE;
                    let task = &self.tasks.list[id];
                    marks.value(&task.value);
                    if task.finished() || id == self.tasks.current {
                        continue;
                    }
                    // A task that has not started has no scope yet.
                    if !task.frames.is_empty() {
                        marks.environment(task.position.env);
                    }
                    for frame in &task.frames {
                        marks.environment(frame.position.env);
                    }
                    for value in &task.stack {
                        marks.value(value);
                    }
                    if let Some(operation) = &task.operation {
                        operation.values(&mut |value| marks.value(value));
                    }
                }
                Node::Result(id) => {
                    let result = &self.results[id];
                    marks.live += 96;
                    marks.value(&result.value);
                    if let Some((code, message)) = &result.error {
                        marks.text(code);
                        marks.text(message);
                    }
                }
            }
        }

        // Arena entries refer to one another by ID; clearing one entry cannot
        // recursively drop another. Every unmarked slot becomes reusable.
        self.free_environments = unmarked(&marks.environments);
        for id in &self.free_environments {
            self.environments[*id] = Environment::default();
        }
        self.free_closures = unmarked(&marks.closures);
        self.free_lists = unmarked(&marks.lists);
        for id in &self.free_lists {
            self.lists[*id] = Vec::new();
        }
        self.free_maps = unmarked(&marks.maps);
        for id in &self.free_maps {
            self.maps[*id] = OrderedMap::default();
        }
        self.free_results = unmarked(&marks.results);
        for id in &self.free_results {
            self.results[*id].value = Value::Unit;
            self.results[*id].error = None;
        }
        self.tasks.free = unmarked(&marks.tasks);
        for id in &self.tasks.free {
            self.tasks.list[*id].value = Value::Unit;
        }
        self.budget.recount(marks.live);
        self.collect_at = self.next_collection(marks.live);
        #[cfg(test)]
        if self.collect_always {
            self.collect_at = 0;
        }
    }
}

#[cfg(test)]
mod acceptance {
    use crate::frontend::compile_bundle;
    use crate::program::Budget;
    use crate::runtime::{entry_function, machine};

    // Collecting before every instruction exposes any value that execution
    // still needs but that no root reaches.
    fn run_collecting_always(source: &'static str) {
        let bundle: &'static [(&str, &str)] = Box::leak(Box::new([
            ("entry.kn", source),
            (
                "part.kn",
                "let shared=[1,[2,3]]; export fn take(){return shared;} export let table=map(); map_set(table,\"k\",[7]);",
            ),
        ]));
        let program = compile_bundle(bundle, "entry.kn").unwrap();
        let mut m = machine(&program);
        m.collect_always = true;
        m.collect_at = 0;
        let main = entry_function(&mut m, "main").unwrap();
        m.call(main, &[]).unwrap();
    }

    #[test]
    fn live_values_survive_collection_at_every_instruction() {
        run_collecting_always(
            r#"
import "part.kn" as part;
fn counter(){var n=0;fn next(){n=n+1;return n+later;}let later=[40][0];return next;}
fn build(depth){if(depth==0){return ["leaf"];}return [build(depth-1),"d"+"x"];}
fn pair(a,b){return [a,b];}
fn main(){
    let next=counter();
    assert(next()==41);assert(next()==42);
    var tree=build(20);var depth=0;
    while(depth<20){assert(tree[1]=="dx");tree=tree[0];depth=depth+1;}
    assert(tree[0]=="leaf");
    let mixed=pair(["left"+"!"],pair(map(),result_ok(["in"+"ner"])));
    assert(mixed[0][0]=="left!");
    assert(result_value(mixed[1][1])[0]=="inner");
    let failed=result_error("co"+"de","mess"+"age");
    assert(result_code(failed)=="code");assert(result_message(failed)=="message");
    let cycle=[];let holder=map();list_append(cycle,holder);map_set(holder,"back",cycle);
    assert(holder["back"][0]["back"]==cycle);
    map_set(holder,"gone",[1]);assert(map_remove(holder,"gone"));assert(!map_has(holder,"gone"));
    assert(part.take()[1][1]==3);assert(part.table["k"][0]==7);
    assert(length(text_split("a,b,c",","))==3);
    assert(bytes_to_list(bytes([1,2]))[1]==2);
}
"#,
        );
    }

    #[test]
    fn suspended_tasks_keep_their_values() {
        run_collecting_always(
            r#"
import "part.kn" as part;
fn deep(depth,held){if(depth==0){assert(result_is_ok(task_wait()));return held;}
    let mine=[held[0]+"."];let inner=deep(depth-1,mine);assert(length(mine[0])<=length(inner[0]));return inner;}
fn hold(text){return deep(12,[text+"b"]);}
fn echo(value){task_yield();return [value,part.take()];}
fn send(pair){let handle=result_value(tcp_connect("127.0.0.1",pair[0]));
    let sent=tcp_write(handle,bytes_from_text("he"+pair[1]));tcp_close(handle);return result_is_ok(sent);}
fn nested(text){let children=[];var i=0;while(i<3){list_append(children,task_spawn(echo,text+to_text(i)));i=i+1;}
    var all="";i=0;while(i<3){all=all+result_value(task_join(children[i]))[0];i=i+1;}return all;}
fn main(){
    let held=task_spawn(hold,"a");
    let unnamed=task_spawn(nested,"x"+"y");
    task_yield();task_yield();task_wake(held);
    let kept=result_value(task_join(held));
    assert(kept[0]=="ab............");
    assert(result_value(task_join(unnamed))=="xy0xy1xy2");
    assert(result_value(task_join(task_spawn(echo,["z"])))[1][1][1]==3);
    var port=20000+clock_now_ms()%20000;var listener=tcp_listen(port);
    while(!result_is_ok(listener)){port=port+1;listener=tcp_listen(port);}
    let sender=task_spawn(send,[port,"l"+"lo"]);
    let peer=result_value(tcp_accept(result_value(listener)));
    assert(result_value(bytes_to_text(result_value(tcp_read(peer,64))))=="hello");
    assert(length(result_value(tcp_read(peer,64)))==0);
    assert(result_value(task_join(sender)));
    tcp_close(peer);tcp_close(result_value(listener));
}
"#,
        );
    }

    #[test]
    fn unreachable_cycles_do_not_exhaust_a_small_ledger() {
        let program = compile_bundle(
            &[(
                "entry.kn",
                "fn main(){var i=0;while(i<4000){let a=[];let m=map();list_append(a,m);map_set(m,\"a\",a);fn f(){return a;}map_set(m,\"f\",f);let r=result_ok(m);i=i+1;}}",
            )],
            "entry.kn",
        )
        .unwrap();
        let mut m = machine(&program);
        m.budget = Budget::with_limit(512 * 1024);
        m.enable_collection();
        let main = entry_function(&mut m, "main").unwrap();
        m.call(main.clone(), &[]).unwrap();
        assert!(m.lists.len() < 4000);
        assert!(m.budget.used() < 512 * 1024);

        // Without collection the same work must still stop at its ledger.
        let mut m = machine(&program);
        m.budget = Budget::with_limit(512 * 1024);
        let main = entry_function(&mut m, "main").unwrap();
        assert!(m
            .call(main, &[])
            .unwrap_err()
            .message
            .contains("memory limit"));
    }
}
