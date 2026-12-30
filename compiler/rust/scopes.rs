//! ==========================================================================
//! KELORIN / Scopes
//!
//! File     : compiler/rust/scopes.rs
//! Purpose  : Prove which scope is active at each instruction before running.
//! Contract : Results are used only when every path to an instruction agrees.
//!            Skipped scopes can never hold the requested name; the expected
//!            slot is a hint that execution confirms before using it.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::*;
use std::collections::HashMap;

const UNKNOWN: usize = usize::MAX;

/// Where a name is expected, counted from the active environment.
#[derive(Clone, Copy, Default)]
pub(crate) struct Place {
    pub(crate) hops: u16,
    pub(crate) slot: u16,
}

struct Site {
    parent: usize,
    // Names declared so far, which is also the next slot.
    size: usize,
}

impl Site {
    fn inside(parent: usize) -> Self {
        Self { parent, size: 0 }
    }
}

pub(crate) struct Scopes {
    sites: Vec<Site>,
    // Modules and functions come first; every later site is a block.
    roots: usize,
    // The active site at each instruction and the site each `Enter` opens.
    active: Vec<usize>,
    opened: Vec<usize>,
    slots: HashMap<(usize, usize), usize>,
}

impl Scopes {
    /// Return nothing when the bytecode does not have one consistent layout.
    pub(crate) fn analyze(program: &Program, names: &[usize], builtins: &[usize]) -> Option<Self> {
        let modules = program.modules.len();
        let mut result = Self::trace(program)?;
        for module in 0..modules {
            for name in builtins {
                result.declare(module, *name);
            }
        }
        for (id, function) in program.functions.iter().enumerate() {
            for name in &function.parameters {
                result.declare(modules + id, names[*name]);
            }
        }
        for (i, active) in program.code.iter().zip(result.active.clone()) {
            let name = match i.op {
                Op::Let | Op::Var => i.operand,
                Op::Function => program.functions[i.operand].name,
                _ => continue,
            };
            if active != UNKNOWN {
                result.declare(active, names[name]);
            }
        }
        Some(result)
    }

    /// Find the scopes of all code that modules can reach, without names.
    pub(crate) fn trace(program: &Program) -> Option<Self> {
        let code = program.code.len();
        let roots = program.modules.len() + program.functions.len();
        let mut result = Self {
            sites: (0..roots).map(|_| Site::inside(UNKNOWN)).collect(),
            roots,
            active: vec![UNKNOWN; code],
            opened: vec![UNKNOWN; code],
            slots: HashMap::new(),
        };
        for (id, module) in program.modules.iter().enumerate() {
            result.visit(program, module.entry, id)?;
        }
        Some(result)
    }

    /// Follow every path from one instruction whose scope is known.
    pub(crate) fn visit(&mut self, program: &Program, entry: usize, site: usize) -> Option<()> {
        let modules = program.modules.len();
        let mut work = vec![(entry, site)];
        while let Some((mut pc, mut current)) = work.pop() {
            while let Some(i) = program.code.get(pc) {
                if self.active[pc] != UNKNOWN {
                    if self.active[pc] != current {
                        return None;
                    }
                    break;
                }
                self.active[pc] = current;
                let root = current < self.roots;
                match i.op {
                    Op::Enter => {
                        self.opened[pc] = self.sites.len();
                        self.sites.push(Site::inside(current));
                        current = self.opened[pc];
                    }
                    Op::Leave if root => return None,
                    Op::Leave => current = self.sites[current].parent,
                    Op::Jump => {
                        pc = i.operand;
                        continue;
                    }
                    Op::JumpFalse | Op::And | Op::Or => work.push((i.operand, current)),
                    Op::Return => break,
                    Op::Halt if root => break,
                    Op::Halt => return None,
                    Op::Export if current >= modules => return None,
                    Op::Function => {
                        let function = modules + i.operand;
                        if self.sites[function].parent != UNKNOWN {
                            return None;
                        }
                        self.sites[function].parent = current;
                        work.push((program.functions[i.operand].entry, function));
                    }
                    _ => {}
                }
                pc += 1;
            }
        }
        Some(())
    }

    /// The scope an instruction runs in, when the instruction was reached.
    pub(crate) fn active(&self, pc: usize) -> Option<usize> {
        self.active.get(pc).copied().filter(|site| *site != UNKNOWN)
    }

    /// The scope opened by an `Enter`.
    pub(crate) fn opened(&self, pc: usize) -> Option<usize> {
        self.opened.get(pc).copied().filter(|site| *site != UNKNOWN)
    }

    pub(crate) fn parent(&self, site: usize) -> Option<usize> {
        Some(self.sites[site].parent).filter(|site| *site != UNKNOWN)
    }

    pub(crate) fn count(&self) -> usize {
        self.sites.len()
    }

    fn declare(&mut self, site: usize, name: usize) {
        let slot = self.sites[site].size;
        self.slots.entry((site, name)).or_insert(slot);
        self.sites[site].size += 1;
    }

    // A block that declares nothing needs no environment at run time.

    fn is_empty_block(&self, site: usize) -> bool {
        site != UNKNOWN && site >= self.roots && self.sites[site].size == 0
    }

    /// True for an `Enter` or `Leave` whose block declares nothing.
    pub(crate) fn elided(&self, program: &Program, pc: usize) -> bool {
        let site = match program.code[pc].op {
            Op::Enter => self.opened[pc],
            Op::Leave => self.active[pc],
            _ => return false,
        };
        self.is_empty_block(site)
    }

    pub(crate) fn place(&self, pc: usize, name: usize) -> Place {
        let mut site = self.active[pc];
        let mut hops = 0;
        while site != UNKNOWN {
            if let Some(slot) = self.slots.get(&(site, name)) {
                return match (u16::try_from(hops), u16::try_from(*slot)) {
                    (Ok(hops), Ok(slot)) => Place { hops, slot },
                    _ => Place::default(),
                };
            }
            if !self.is_empty_block(site) {
                hops += 1;
            }
            site = self.sites[site].parent;
        }
        Place::default()
    }
}
