//! ==========================================================================
//! KELORIN / Bounded compiler value transfer
//!
//! File     : compiler/rust/compiler_bridge.rs
//! Purpose  : Bounded compiler value transfer.
//! Contract : Bounded operations with explicit validation and ownership.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::{Outcome, Program};
use crate::runtime::{self, Machine, Value};

#[derive(Clone, Debug)]
pub enum Data {
    Unit,
    Integer(i64),
    Boolean(bool),
    Text(String),
    Bytes(Vec<u8>),
    List(Vec<Data>),
    Map(Vec<(String, Data)>),
}

impl Data {
    pub fn field(&self, key: &str) -> Option<&Self> {
        if let Self::Map(items) = self {
            items
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
        } else {
            None
        }
    }
    pub fn text(&self) -> Option<&str> {
        if let Self::Text(value) = self {
            Some(value)
        } else {
            None
        }
    }
    pub fn list(&self) -> Option<&[Self]> {
        if let Self::List(value) = self {
            Some(value)
        } else {
            None
        }
    }
}

#[derive(Default)]
struct Transfer {
    nodes: usize,
    bytes: usize,
    expanded: bool,
}

impl Transfer {
    fn charge(&mut self, machine: &Machine<'_>, depth: usize, bytes: usize) -> Outcome<()> {
        self.nodes += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        let scale = if self.expanded { 16 } else { 1 };
        if depth > 48 || self.nodes > 131072 * scale || self.bytes > 4 * 1024 * 1024 * scale {
            return Err(machine.error("compiler transfer limit exceeded"));
        }
        Ok(())
    }
}

fn import(
    machine: &mut Machine<'_>,
    value: &Data,
    depth: usize,
    budget: &mut Transfer,
) -> Outcome<Value> {
    budget.charge(machine, depth, 32)?;
    Ok(match value {
        Data::Unit => Value::Unit,
        Data::Integer(value) => Value::Int(*value),
        Data::Boolean(value) => Value::Bool(*value),
        Data::Text(value) => {
            budget.charge(machine, depth, value.len())?;
            machine.text(value)?
        }
        Data::Bytes(value) => {
            budget.charge(machine, depth, value.len())?;
            machine.charge(value.len())?;
            Value::Bytes(value.clone().into())
        }
        Data::List(items) => {
            let mut values = Vec::new();
            for item in items {
                values.push(import(machine, item, depth + 1, budget)?);
            }
            machine.list(values)?
        }
        Data::Map(items) => {
            let result = machine.data_call(7, &[])?;
            for (name, item) in items {
                budget.charge(machine, depth, name.len())?;
                let key = machine.text(name)?;
                let value = import(machine, item, depth + 1, budget)?;
                machine.data_call(8, &[result.clone(), key, value])?;
            }
            result
        }
    })
}

fn export(
    machine: &Machine<'_>,
    value: &Value,
    depth: usize,
    budget: &mut Transfer,
) -> Outcome<Data> {
    budget.charge(machine, depth, 32)?;
    Ok(match value {
        Value::Unit => Data::Unit,
        Value::Int(value) => Data::Integer(*value),
        Value::Bool(value) => Data::Boolean(*value),
        Value::Text(value, _) => {
            budget.charge(machine, depth, value.len())?;
            Data::Text(value.to_string())
        }
        Value::Bytes(value) => {
            budget.charge(machine, depth, value.len())?;
            Data::Bytes(value.to_vec())
        }
        Value::List(id) => {
            let mut values = Vec::new();
            for item in &machine.lists[*id] {
                values.push(export(machine, item, depth + 1, budget)?);
            }
            Data::List(values)
        }
        Value::Map(id) => {
            let mut values = Vec::new();
            for (name, item) in machine.maps[*id].entries.iter().flatten() {
                budget.charge(machine, depth, name.len())?;
                values.push((name.to_string(), export(machine, item, depth + 1, budget)?));
            }
            Data::Map(values)
        }
        _ => return Err(machine.error("compiler boundary requires plain data")),
    })
}

// Ordinary requests retain their original VM budgets. Generation requests use
// the separate compiler profile. Arena identities never escape; copied cycles
// terminate at the transfer-depth boundary in both profiles.

pub fn invoke(program: &Program, function: &str, arguments: &[Data]) -> Outcome<Data> {
    invoke_profile(program, function, arguments, false)
}

pub(crate) fn invoke_compiler(
    program: &Program,
    function: &str,
    arguments: &[Data],
) -> Outcome<Data> {
    invoke_profile(program, function, arguments, true)
}

fn invoke_profile(
    program: &Program,
    function: &str,
    arguments: &[Data],
    expanded: bool,
) -> Outcome<Data> {
    let mut machine = if expanded {
        runtime::compiler_machine(program)
    } else {
        runtime::machine(program)
    };
    let target = runtime::entry_function(&mut machine, function)?;
    let mut budget = Transfer {
        expanded,
        ..Transfer::default()
    };
    let mut values = Vec::new();
    for argument in arguments {
        values.push(import(&mut machine, argument, 0, &mut budget)?);
    }
    let result = machine.call(target, &values)?;
    export(
        &machine,
        &result,
        0,
        &mut Transfer {
            expanded,
            ..Transfer::default()
        },
    )
}
