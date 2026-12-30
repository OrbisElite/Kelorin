//! ==========================================================================
//! KELORIN / Bindings
//!
//! File     : compiler/rust/bindings.rs
//! Purpose  : Decide which declarations each name in a program can reach.
//! Contract : Nothing runs. A declaration is left out of a result only when
//!            no execution can find it there, so an empty result proves that
//!            the name is missing.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{frontend::Statement, program::*, runtime, scopes::Scopes};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// More candidates than this are never needed to prove anything.
const CANDIDATE_LIMIT: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    Builtin(usize),
    Parameter,
    Function(usize),
    Let,
    Var,
}

pub(crate) struct Binding {
    pub(crate) origin: Origin,
    pub(crate) name: usize,
    pub(crate) scope: usize,
    // Builtins and parameters exist before any instruction runs.
    pub(crate) pc: Option<usize>,
    slot: usize,
    fact: usize,
}

/// One name in one scope with all of its declarations.
struct Slot {
    unbound: usize,
    members: Vec<usize>,
}

/// What may be true at one instruction, as a set of numbered facts. Every slot
/// has one fact for "not declared yet" and one for each of its declarations.
#[derive(Clone, PartialEq)]
struct Facts(Vec<u64>);

impl Facts {
    fn empty(count: usize) -> Self {
        Self(vec![0; count / 64 + 1])
    }
    fn has(&self, fact: usize) -> bool {
        self.0[fact / 64] >> (fact % 64) & 1 == 1
    }
    fn add(&mut self, fact: usize) {
        self.0[fact / 64] |= 1 << (fact % 64);
    }
    fn remove(&mut self, fact: usize) {
        self.0[fact / 64] &= !(1 << (fact % 64));
    }
    /// Returns true when the other set added something.
    fn join(&mut self, other: &Self) -> bool {
        let mut changed = false;
        for (word, more) in self.0.iter_mut().zip(&other.0) {
            changed |= *more & !*word != 0;
            *word |= more;
        }
        changed
    }
}

/// The declarations a read or an assignment may find.
#[derive(Default)]
pub(crate) struct Targets {
    pub(crate) bindings: Vec<usize>,
    // False when only the first candidates were kept.
    pub(crate) complete: bool,
    pub(crate) assignable: bool,
}

/// The declarations and scopes of a program, which following paths never changes.
pub(crate) struct Layout<'a> {
    pub(crate) program: &'a Program,
    pub(crate) names: Vec<usize>,
    pub(crate) scopes: Scopes,
    pub(crate) list: Vec<Binding>,
    slots: Vec<Slot>,
    index: HashMap<(usize, usize), usize>,
    // Slots of each scope, and the function or module that runs each scope.
    contents: Vec<Vec<usize>>,
    owners: Vec<usize>,
    // Number of facts about the scopes that each function or module runs.
    facts: Vec<usize>,
    declared: HashMap<usize, usize>,
    joins: Vec<bool>,
}

/// What following every path has proved.
pub(crate) struct Flow {
    pub(crate) targets: HashMap<usize, Targets>,
    // Declarations that always repeat an earlier one, with that earlier one.
    pub(crate) duplicates: Vec<(usize, usize)>,
    // Instructions that some path from the start of their code can reach.
    pub(crate) reached: Vec<bool>,
    // Declarations that some instruction may read or assign.
    pub(crate) read: Vec<bool>,
    pub(crate) written: Vec<bool>,
    // Facts when a function was created, and when a module finished.
    created: HashMap<usize, Facts>,
    finished: HashMap<usize, Facts>,
}

impl<'a> Layout<'a> {
    /// Returns nothing when the bytecode does not have one consistent layout.
    pub(crate) fn build(program: &'a Program, outline: &[Statement]) -> Option<Self> {
        let (_, names, builtins) = runtime::name_ids(program);
        let mut scopes = Scopes::trace(program)?;
        // Statements after a return still have a scope: that of their block.
        for statement in outline {
            let before = statement
                .previous
                .and_then(|id| scopes.active(outline[id].pc));
            if let (None, Some(site)) = (scopes.active(statement.pc), before) {
                scopes.visit(program, statement.pc, site)?;
            }
        }
        let count = scopes.count();
        let mut result = Self {
            program,
            names,
            list: Vec::new(),
            slots: Vec::new(),
            index: HashMap::new(),
            contents: vec![Vec::new(); count],
            owners: owners(&scopes, program),
            facts: vec![0; count],
            declared: HashMap::new(),
            joins: joins(program),
            scopes,
        };
        result.collect(&builtins);
        Some(result)
    }

    pub(crate) fn is_module(&self, scope: usize) -> bool {
        scope < self.program.modules.len()
    }

    pub(crate) fn text(&self, name: usize) -> &str {
        match name.checked_sub(self.program.constants.len()) {
            None => &self.program.constants[name],
            Some(builtin) => runtime::BUILTINS[builtin].0,
        }
    }

    /// All declarations of a name in one scope, whether or not they have run.
    pub(crate) fn members(&self, scope: usize, name: usize) -> &[usize] {
        self.index
            .get(&(scope, name))
            .map_or(&[], |slot| &self.slots[*slot].members)
    }

    /// Names declared in one scope.
    pub(crate) fn declared_in(&self, scope: usize) -> impl Iterator<Item = usize> + '_ {
        self.contents[scope]
            .iter()
            .map(|slot| self.list[self.slots[*slot].members[0]].name)
    }

    /// Every declaration of a name in the scopes around a place.
    pub(crate) fn visible(&self, scope: usize, name: usize) -> Vec<usize> {
        self.around(scope)
            .flat_map(|scope| self.members(scope, name).iter().copied())
            .collect()
    }

    /// A scope followed by all scopes that contain it.
    pub(crate) fn around(&self, scope: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(scope), |scope| self.scopes.parent(*scope))
    }

    fn collect(&mut self, builtins: &[usize]) {
        let program = self.program;
        let modules = program.modules.len();
        for module in 0..modules {
            for (id, name) in builtins.iter().enumerate() {
                self.declare(module, *name, Origin::Builtin(id), None);
            }
        }
        for (id, function) in program.functions.iter().enumerate() {
            for name in &function.parameters {
                self.declare(modules + id, self.names[*name], Origin::Parameter, None);
            }
        }
        for (pc, i) in program.code.iter().enumerate() {
            let (name, origin) = match i.op {
                Op::Let => (i.operand, Origin::Let),
                Op::Var => (i.operand, Origin::Var),
                Op::Function => (
                    program.functions[i.operand].name,
                    Origin::Function(i.operand),
                ),
                _ => continue,
            };
            if let Some(scope) = self.scopes.active(pc) {
                self.declare(scope, self.names[name], origin, Some(pc));
            }
        }
    }

    fn declare(&mut self, scope: usize, name: usize, origin: Origin, pc: Option<usize>) {
        let owner = self.owners[scope];
        let slot = *self.index.entry((scope, name)).or_insert_with(|| {
            self.slots.push(Slot {
                unbound: self.facts[owner],
                members: Vec::new(),
            });
            self.facts[owner] += 1;
            self.contents[scope].push(self.slots.len() - 1);
            self.slots.len() - 1
        });
        let id = self.list.len();
        self.slots[slot].members.push(id);
        self.list.push(Binding {
            origin,
            name,
            scope,
            pc,
            slot,
            fact: self.facts[owner],
        });
        self.facts[owner] += 1;
        if let Some(pc) = pc {
            self.declared.insert(pc, id);
        }
    }

    // Repeat until no path adds a fact to the start of any straight run of
    // instructions. Facts are only ever added, so this always ends.

    fn settle(&self, entry: usize, start: Facts) -> BTreeMap<usize, Facts> {
        let mut inputs = BTreeMap::from([(entry, start)]);
        let mut work = BTreeSet::from([entry]);
        while let Some(pc) = work.pop_first() {
            let facts = inputs[&pc].clone();
            for (target, facts) in self.advance(pc, facts, &mut |_, _| {}) {
                let changed = match inputs.get_mut(&target) {
                    Some(known) => known.join(&facts),
                    None => {
                        inputs.insert(target, facts);
                        true
                    }
                };
                if changed {
                    work.insert(target);
                }
            }
        }
        inputs
    }

    // Walk to the next place where paths meet and return what arrives there.

    fn advance(
        &self,
        start: usize,
        mut facts: Facts,
        seen: &mut dyn FnMut(usize, &Facts),
    ) -> Vec<(usize, Facts)> {
        let mut leaving = Vec::new();
        let mut pc = start;
        while let Some(i) = self.program.code.get(pc) {
            if pc != start && self.joins[pc] {
                leaving.push((pc, facts));
                break;
            }
            seen(pc, &facts);
            match i.op {
                Op::Return | Op::Halt => break,
                Op::Jump => {
                    leaving.push((i.operand, facts));
                    break;
                }
                Op::JumpFalse | Op::And | Op::Or => leaving.push((i.operand, facts.clone())),
                Op::Enter => {
                    if let Some(scope) = self.scopes.opened(pc) {
                        self.open(scope, &mut facts);
                    }
                }
                op if declares(op) => self.bind(pc, &mut facts),
                _ => {}
            }
            pc += 1;
        }
        leaving
    }

    // A scope starts with its builtins or parameters and nothing else.
    fn open(&self, scope: usize, facts: &mut Facts) {
        for slot in &self.contents[scope] {
            let slot = &self.slots[*slot];
            facts.add(slot.unbound);
            for id in &slot.members {
                let binding = &self.list[*id];
                if binding.pc.is_none() {
                    facts.remove(slot.unbound);
                    facts.add(binding.fact);
                } else {
                    facts.remove(binding.fact);
                }
            }
        }
    }

    // Execution continues after a declaration only if the name was free. When
    // it never is, both declarations stay so that later code is not judged by
    // a state that cannot occur.

    fn bind(&self, pc: usize, facts: &mut Facts) {
        let Some(id) = self.declared.get(&pc) else {
            return;
        };
        let slot = &self.slots[self.list[*id].slot];
        if facts.has(slot.unbound) {
            facts.remove(slot.unbound);
            for other in &slot.members {
                facts.remove(self.list[*other].fact);
            }
        }
        facts.add(self.list[*id].fact);
    }
}

impl Flow {
    // A function is always recorded after the function that contains it, so the
    // facts at its creation are known before its own body is followed.

    pub(crate) fn follow(layout: &Layout<'_>) -> Self {
        let program = layout.program;
        let mut flow = Self {
            targets: HashMap::new(),
            duplicates: Vec::new(),
            reached: vec![false; program.code.len()],
            read: vec![false; layout.list.len()],
            written: vec![false; layout.list.len()],
            created: HashMap::new(),
            finished: HashMap::new(),
        };
        for (id, module) in program.modules.iter().enumerate() {
            flow.follow_body(layout, module.entry, id);
        }
        for (id, function) in program.functions.iter().enumerate() {
            let root = program.modules.len() + id;
            if layout.scopes.active(function.entry) == Some(root) {
                flow.follow_body(layout, function.entry, root);
            }
        }
        // Code behind a return never runs, but its names can still be judged.
        for pc in 0..program.code.len() {
            if !flow.reached[pc] {
                flow.resolve_at(layout, pc, None);
            }
        }
        flow
    }

    fn follow_body(&mut self, layout: &Layout<'_>, entry: usize, root: usize) {
        let mut start = Facts::empty(layout.facts[root]);
        layout.open(root, &mut start);
        for (pc, facts) in layout.settle(entry, start) {
            layout.advance(pc, facts, &mut |pc, facts| {
                self.observe(layout, pc, root, facts);
            });
        }
    }

    /// Declarations of a name that remain when a module has finished loading.
    /// Returns nothing when the module can never finish.
    pub(crate) fn final_members(
        &self,
        layout: &Layout<'_>,
        module: usize,
        name: usize,
    ) -> Option<Vec<usize>> {
        let facts = self.finished.get(&module)?;
        let members = layout.members(module, name).iter().copied();
        Some(
            members
                .filter(|id| facts.has(layout.list[*id].fact))
                .collect(),
        )
    }

    fn observe(&mut self, layout: &Layout<'_>, pc: usize, root: usize, facts: &Facts) {
        self.reached[pc] = true;
        let i = layout.program.code[pc];
        if declares(i.op) {
            self.note_duplicate(layout, pc, facts);
        }
        match i.op {
            Op::Function => {
                let mut after = facts.clone();
                layout.bind(pc, &mut after);
                let function = layout.program.modules.len() + i.operand;
                self.created.insert(function, after);
            }
            Op::Halt => {
                self.finished.insert(root, facts.clone());
            }
            _ => self.resolve_at(layout, pc, Some(facts)),
        }
    }

    fn note_duplicate(&mut self, layout: &Layout<'_>, pc: usize, facts: &Facts) {
        let Some(id) = layout.declared.get(&pc) else {
            return;
        };
        let slot = &layout.slots[layout.list[*id].slot];
        if facts.has(slot.unbound) {
            return;
        }
        let earlier = slot
            .members
            .iter()
            .find(|other| facts.has(layout.list[**other].fact));
        if let Some(earlier) = earlier {
            self.duplicates.push((*id, *earlier));
        }
    }

    fn resolve_at(&mut self, layout: &Layout<'_>, pc: usize, facts: Option<&Facts>) {
        let i = layout.program.code[pc];
        let (Op::Load | Op::Set, Some(scope)) = (i.op, layout.scopes.active(pc)) else {
            return;
        };
        let name = layout.names[i.operand];
        let mut found = self.resolve(layout, scope, name, facts);
        let targets = Targets {
            complete: found.len() <= CANDIDATE_LIMIT,
            assignable: found
                .iter()
                .any(|id| layout.list[*id].origin == Origin::Var),
            bindings: found.iter().copied().take(CANDIDATE_LIMIT).collect(),
        };
        // One mistake is enough: do not also call its declaration unused.
        let mistaken = !targets.assignable && i.op == Op::Set || found.is_empty();
        if found.is_empty() {
            found = layout.visible(scope, name);
        }
        for id in found {
            self.read[id] |= i.op == Op::Load || mistaken;
            self.written[id] |= i.op == Op::Set;
        }
        self.targets.insert(pc, targets);
    }

    // The running function follows known paths. An enclosing one may have
    // continued since this function was created, so there every declaration
    // that was still missing at that time may exist by now.

    fn resolve(
        &self,
        layout: &Layout<'_>,
        scope: usize,
        name: usize,
        facts: Option<&Facts>,
    ) -> Vec<usize> {
        let mut found = Vec::new();
        let mut owner = layout.owners[scope];
        let mut facts = facts;
        let mut late = facts.is_none();
        let mut next = Some(scope);
        while let Some(scope) = next {
            if layout.owners[scope] != owner {
                facts = self.created.get(&owner);
                late = true;
                owner = layout.owners[scope];
            }
            if let Some(slot) = layout.index.get(&(scope, name)) {
                let slot = &layout.slots[*slot];
                let open = facts.map_or(true, |facts| facts.has(slot.unbound));
                found.extend(slot.members.iter().filter(|id| {
                    (open && late) || facts.is_some_and(|facts| facts.has(layout.list[**id].fact))
                }));
                if !open {
                    break;
                }
            }
            next = layout.scopes.parent(scope);
        }
        found
    }
}

fn declares(op: Op) -> bool {
    matches!(op, Op::Let | Op::Var | Op::Function)
}

// Blocks belong to the function or module that contains them. A block always
// has a higher number than the scope around it.
fn owners(scopes: &Scopes, program: &Program) -> Vec<usize> {
    let roots = program.modules.len() + program.functions.len();
    let mut owners: Vec<usize> = (0..scopes.count()).collect();
    for scope in roots..scopes.count() {
        if let Some(parent) = scopes.parent(scope) {
            owners[scope] = owners[parent];
        }
    }
    owners
}

fn joins(program: &Program) -> Vec<bool> {
    let mut joins = vec![false; program.code.len()];
    for i in &program.code {
        if matches!(i.op, Op::Jump | Op::JumpFalse | Op::And | Op::Or) {
            if let Some(join) = joins.get_mut(i.operand) {
                *join = true;
            }
        }
    }
    joins
}
