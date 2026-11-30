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
    runtime::{Machine, OrderedMap, Value},
};
use std::rc::Rc;
impl Machine<'_> {
    pub fn require_text(&self, v: &Value, message: &str) -> Outcome<Rc<str>> {
        if let Value::Text(s) = v {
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
            Value::Text(s) => {
                let i = self.checked_index(&index, s.chars().count())?;
                let c = s
                    .chars()
                    .nth(i)
                    .ok_or_else(|| self.error("index out of bounds"))?;
                self.text(c.to_string())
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
            self.charge(96)?;
            let i = self.maps.len();
            self.maps.push(OrderedMap::default());
            return Ok(Value::Map(i));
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
                    .filter_map(|e| e.as_ref().map(|(k, _)| Value::Text(k.clone())))
                    .collect();
                return self.list(keys);
            }
            let key = self.require_text(&args[1], "map key must be text")?;
            let existing = self.maps[map].index.get(&key).copied();
            match id {
                8 => {
                    if let Some(i) = existing {
                        self.maps[map].entries[i] = Some((key, args[2].clone()));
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
                if size > TEXT_LIMIT {
                    return Err(self.error("string length limit exceeded"));
                }
                pieces.push(s);
            }
            let refs: Vec<&str> = pieces.iter().map(|s| s.as_ref()).collect();
            self.text(refs.join(&sep))
        } else {
            let s = self.require_text(&args[0], "text operation requires text")?;
            if id == 13 {
                let (start, end) = self.bounds(
                    &args[1],
                    &args[2],
                    s.chars().count(),
                    "slice bounds must be integers",
                    "slice bounds out of range",
                )?;
                return self.text(s.chars().skip(start).take(end - start).collect::<String>());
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
