//! ==========================================================================
//! KELORIN / Data
//!
//! File     : compiler/rust/data.rs
//! Purpose  : Preserve reference identity, insertion order, and scalar
//!            indexing.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    program::*,
    runtime::{Machine, Value},
};
use std::{fmt::Write, rc::Rc};

// Text with as many scalars as bytes is ASCII, where a scalar index is already an
// offset. Other text is scanned once, from its start to the end of the range.

fn scalar_range(text: &str, scalars: u32, start: usize, end: usize) -> &str {
    if text.len() == scalars as usize {
        return &text[start..end];
    }
    let offset = |text: &str, index: usize| {
        text.char_indices()
            .nth(index)
            .map_or(text.len(), |(offset, _)| offset)
    };
    let tail = &text[offset(text, start)..];
    &tail[..offset(tail, end - start)]
}

impl Machine<'_> {
    pub fn require_text(&self, v: &Value, message: &str) -> Outcome<Rc<str>> {
        if let Value::Text(s, _) = v {
            Ok(s.clone())
        } else {
            Err(self.error(message))
        }
    }
    pub fn require_integer(&self, v: &Value, message: &str) -> Outcome<i64> {
        if let Value::Int(n) = v {
            Ok(*n)
        } else {
            Err(self.error(message))
        }
    }
    pub fn bounds(
        &self,
        a: &Value,
        b: &Value,
        len: usize,
        types: &str,
        range: &str,
    ) -> Outcome<(usize, usize)> {
        let start = self.require_integer(a, types)?;
        let end = self.require_integer(b, types)?;
        if start < 0 || end < start || end as u64 > len as u64 {
            return Err(self.error(range));
        }
        Ok((start as usize, end as usize))
    }
    fn checked_index(&self, v: &Value, len: usize) -> Outcome<usize> {
        let n = self.require_integer(v, "index must be an integer")?;
        if n < 0 || n as u64 >= len as u64 {
            return Err(self.error("index out of bounds"));
        }
        Ok(n as usize)
    }
    pub fn index(&mut self, v: Value, index: Value) -> Outcome<Value> {
        match v {
            Value::List(id) => {
                let i = self.checked_index(&index, self.lists[id].len())?;
                Ok(self.lists[id][i].clone())
            }
            Value::Map(id) => {
                let key = self.require_text(&index, "map key must be text")?;
                let i = self.maps[id]
                    .index
                    .get(&key)
                    .ok_or_else(|| self.error("map key does not exist"))?;
                Ok(self.maps[id].entries[*i]
                    .as_ref()
                    .expect("indexed map entry")
                    .1
                    .clone())
            }
            Value::Text(s, scalars) => {
                let i = self.checked_index(&index, scalars as usize)?;
                self.text(scalar_range(&s, scalars, i, i + 1))
            }
            Value::Bytes(b) => {
                let i = self.require_integer(&index, "byte index must be an integer")?;
                if i < 0 || i as u64 >= b.len() as u64 {
                    return Err(self.error("byte index out of bounds"));
                }
                Ok(Value::Int(b[i as usize] as i64))
            }
            _ => Err(self.error("indexing requires a list, map, text, or bytes")),
        }
    }
    fn append(&mut self, id: usize, v: Value) -> Outcome<()> {
        if self.lists[id].len() >= self.collection_limit {
            return Err(self.error("collection size limit exceeded"));
        }
        if self.lists[id].len() == self.lists[id].capacity() {
            let extra = self.lists[id].capacity().max(8);
            self.charge(extra * std::mem::size_of::<Value>())?;
            self.lists[id].reserve_exact(extra);
        }
        self.lists[id].push(v);
        Ok(())
    }
    pub fn to_text(&mut self, value: &Value) -> Outcome<Value> {
        match value {
            Value::Int(n) => self.compose(|text| {
                // Writing to a string cannot fail.
                let _ = write!(text, "{n}");
            }),
            Value::Float(n) => self.text(float_text(*n)),
            Value::Bool(b) => self.text(b.to_string()),
            Value::Text(..) => Ok(value.clone()),
            _ => Err(self.error("to_text requires a number, boolean, or text")),
        }
    }
    // Floats are always finite: results outside the range fail like integers do.

    fn finite(&self, value: f64) -> Outcome<Value> {
        if value.is_finite() {
            Ok(Value::Float(value))
        } else {
            Err(self.error("float overflow"))
        }
    }
    pub fn float_binary(&self, op: Op, x: f64, y: f64) -> Outcome<Value> {
        if y == 0.0 && matches!(op, Op::Div | Op::Mod) {
            return Err(self.error("division by zero"));
        }
        match op {
            Op::Add => self.finite(x + y),
            Op::Sub => self.finite(x - y),
            Op::Mul => self.finite(x * y),
            Op::Div => self.finite(x / y),
            Op::Mod => self.finite(x % y),
            Op::Lt => Ok(Value::Bool(x < y)),
            Op::Le => Ok(Value::Bool(x <= y)),
            Op::Gt => Ok(Value::Bool(x > y)),
            Op::Ge => Ok(Value::Bool(x >= y)),
            _ => Err(self.error("invalid binary instruction")),
        }
    }
    pub fn float_call(&mut self, id: usize, value: &Value) -> Outcome<Value> {
        if id == 49 {
            let n = self.require_integer(value, "float requires an integer")?;
            return Ok(Value::Float(n as f64));
        }
        if id == 50 {
            let text = self.require_text(value, "to_float requires text")?;
            return match parse_float(&text) {
                Ok(n) => self.result(Value::Float(n), None),
                Err(FloatError::Syntax) => {
                    self.operation_error("invalid_float", "Text is not a decimal number.")
                }
                Err(FloatError::Range) => {
                    self.operation_error("float_range", "Number is outside the float range.")
                }
            };
        }
        let Value::Float(n) = *value else {
            return Err(self.error("float operation requires a float"));
        };
        match id {
            51 => {
                // Both bounds are exact powers of two; the upper one is excluded.
                let limit = 9_223_372_036_854_775_808.0;
                if n < -limit || n >= limit {
                    return Err(self.error("integer overflow"));
                }
                Ok(Value::Int(n as i64))
            }
            52 if n < 0.0 => Err(self.error("square root of a negative number")),
            52 => Ok(Value::Float(n.sqrt())),
            53 => Ok(Value::Int(n.to_bits() as i64)),
            _ => Err(self.error("invalid float function")),
        }
    }
    // An optional minus sign and ASCII digits; nothing else is trimmed or skipped.

    pub fn to_integer(&mut self, value: &Value) -> Outcome<Value> {
        let text = self.require_text(value, "to_integer requires text")?;
        let digits = text.strip_prefix('-').unwrap_or(&text);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return self.operation_error("invalid_integer", "Text is not a decimal integer.");
        }
        match text.parse() {
            Ok(n) => self.result(Value::Int(n), None),
            Err(_) => self.operation_error(
                "integer_range",
                "Integer is outside the signed 64-bit range.",
            ),
        }
    }
    pub fn data_call(&mut self, id: usize, args: &[Value]) -> Outcome<Value> {
        if id <= 6 {
            let list = if let Value::List(i) = args[0] {
                i
            } else {
                return Err(self.error("list operation requires a list"));
            };
            match id {
                4 => self.append(list, args[1].clone())?,
                5 => {
                    return self.lists[list]
                        .pop()
                        .ok_or_else(|| self.error("cannot pop an empty list"))
                }
                6 => {
                    let i = self.checked_index(&args[1], self.lists[list].len())?;
                    self.lists[list][i] = args[2].clone();
                }
                _ => return Err(self.error("invalid data function")),
            };
            return Ok(Value::Unit);
        }
        if id == 7 {
            return self.map();
        }
        if id <= 12 {
            let map = if let Value::Map(i) = args[0] {
                i
            } else {
                return Err(self.error("map operation requires a map"));
            };
            if id == 12 {
                let keys = self.maps[map]
                    .entries
                    .iter()
                    .filter_map(|e| e.as_ref().map(|(k, _)| Value::text(k.clone())))
                    .collect();
                return self.list(keys);
            }
            let key = self.require_text(&args[1], "map key must be text")?;
            let existing = self.maps[map].index.get(&key).copied();
            match id {
                8 => {
                    if let Some(i) = existing {
                        self.maps[map].entries[i]
                            .as_mut()
                            .expect("indexed map entry")
                            .1 = args[2].clone();
                    } else {
                        if self.maps[map].index.len() >= self.collection_limit {
                            return Err(self.error("collection size limit exceeded"));
                        }
                        self.charge(key.len() + 160)?;
                        // Compact tombstones to keep iteration proportional to live entries.
                        if self.maps[map].entries.len() > self.maps[map].index.len() * 2 + 64 {
                            let m = &mut self.maps[map];
                            m.entries.retain(Option::is_some);
                            m.index.clear();
                            for (i, e) in m.entries.iter().enumerate() {
                                if let Some((k, _)) = e {
                                    m.index.insert(k.clone(), i);
                                }
                            }
                        }
                        let m = &mut self.maps[map];
                        let i = m.entries.len();
                        m.entries.push(Some((key.clone(), args[2].clone())));
                        m.index.insert(key, i);
                    }
                    Ok(Value::Unit)
                }
                9 => {
                    let i = existing.ok_or_else(|| self.error("map key does not exist"))?;
                    Ok(self.maps[map].entries[i]
                        .as_ref()
                        .expect("indexed map entry")
                        .1
                        .clone())
                }
                10 => Ok(Value::Bool(existing.is_some())),
                11 => {
                    if let Some(i) = existing {
                        self.maps[map].entries[i] = None;
                        self.maps[map].index.remove(&key);
                    }
                    Ok(Value::Bool(existing.is_some()))
                }
                _ => Err(self.error("invalid data function")),
            }
        } else if id == 16 {
            let list = if let Value::List(i) = args[0] {
                i
            } else {
                return Err(self.error("text_join requires a list of text"));
            };
            let sep = self.require_text(&args[1], "text separator must be text")?;
            let mut size = 0;
            let mut pieces = Vec::new();
            for v in &self.lists[list] {
                let s = self.require_text(v, "text_join requires a list of text")?;
                size += s.len() + if pieces.is_empty() { 0 } else { sep.len() };
                if size > self.text_limit {
                    return Err(self.error("string length limit exceeded"));
                }
                pieces.push(s);
            }
            let refs: Vec<&str> = pieces.iter().map(|s| s.as_ref()).collect();
            self.text(refs.join(&sep))
        } else {
            let s = self.require_text(&args[0], "text operation requires text")?;
            if id == 13 {
                let scalars = match args[0] {
                    Value::Text(_, scalars) => scalars,
                    _ => 0,
                };
                let (start, end) = self.bounds(
                    &args[1],
                    &args[2],
                    scalars as usize,
                    "slice bounds must be integers",
                    "slice bounds out of range",
                )?;
                return self.text(scalar_range(&s, scalars, start, end));
            }
            let pattern = self.require_text(&args[1], "text pattern must be text")?;
            if id == 14 {
                return Ok(Value::Bool(s.contains(pattern.as_ref())));
            }
            if pattern.is_empty() {
                return Err(self.error("text_split separator must not be empty"));
            }
            let mut values = Vec::new();
            for part in s.split(pattern.as_ref()) {
                if values.len() >= self.collection_limit {
                    return Err(self.error("collection size limit exceeded"));
                }
                values.push(self.text(part)?);
            }
            self.list(values)
        }
    }
}
