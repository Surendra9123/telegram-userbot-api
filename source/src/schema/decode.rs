// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{Kind, Schema};
use base64::Engine;
use crate::constants::methods::DEEPEST_OBJECT;
use crate::constants::telegram::{FLAG_FIELDS, NO, VECTOR, YES};
use serde_json::{Map, Number, Value};

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let out = self.data.get(self.at..self.at.saturating_add(n)).ok_or("the answer ends too early")?;
        self.at += n;
        Ok(out)
    }

    fn word(&mut self) -> Result<u32, String> {
        Ok(self.take(4)?.try_into().map(u32::from_le_bytes).unwrap_or_default())
    }

    fn long(&mut self) -> Result<[u8; 8], String> {
        Ok(self.take(8)?.try_into().unwrap_or_default())
    }

    fn bytes(&mut self) -> Result<&'a [u8], String> {
        let first = self.take(1)?[0] as usize;
        let (head, size) = if first < 254 { (1, first) } else { (4, self.take(3)?.iter().rev().fold(0, |n, b| n << 8 | *b as usize)) };
        let out = self.take(size)?;
        self.take((head + size).wrapping_neg() & 3)?;
        Ok(out)
    }
}

pub fn base64_of(data: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(data)
}

impl Schema {
    pub fn read(&self, kind: &Kind, data: &[u8]) -> Result<Value, String> {
        let mut from = Reader { data, at: 0 };
        let out = self.value(kind, &mut from, 0)?;
        match from.at == data.len() {
            true => Ok(out),
            false => Err(format!("{} bytes too many in the answer", data.len() - from.at)),
        }
    }

    pub fn read_object(&self, data: &[u8]) -> Result<Value, String> {
        self.read(&Kind::Query, data)
    }

    fn value(&self, kind: &Kind, from: &mut Reader, depth: usize) -> Result<Value, String> {
        if depth > DEEPEST_OBJECT {
            return Err("the answer is nested too deeply".into());
        }
        Ok(match kind {
            Kind::Flags | Kind::Int => Value::from(from.word()? as i32),
            Kind::Long => Value::from(i64::from_le_bytes(from.long()?)),
            Kind::Double => Number::from_f64(f64::from_le_bytes(from.long()?)).map_or(Value::Null, Value::Number),
            Kind::Text => Value::from(String::from_utf8_lossy(from.bytes()?).into_owned()),
            Kind::Bytes => Value::from(base64_of(from.bytes()?)),
            Kind::Wide(n) => Value::from(base64_of(from.take(*n)?)),
            Kind::True => Value::Bool(true),
            Kind::Bool => match from.word()? {
                YES => Value::Bool(true),
                NO => Value::Bool(false),
                other => return Err(format!("{other:08x} is neither true nor false")),
            },
            Kind::List(inner) => {
                let head = from.word()?;
                if head != VECTOR {
                    return Err(format!("a list was expected, not {head:08x}"));
                }
                self.list(inner, from, depth)?
            }
            Kind::Object(_) | Kind::Query => {
                let id = from.word()?;
                match id {
                    YES => return Ok(Value::Bool(true)),
                    NO => return Ok(Value::Bool(false)),
                    VECTOR => return self.list(&Kind::Query, from, depth),
                    _ => {}
                }
                let def = self.by_id.get(&id).ok_or_else(|| format!("unknown object {id:08x}"))?;
                let mut out = Map::with_capacity(def.fields.len() + 1);
                out.insert("_".into(), Value::from(&*def.name));
                let (mut flags, mut found) = ([0u32; FLAG_FIELDS], 0);
                for field in &def.fields {
                    if field.kind == Kind::Flags {
                        flags[found] = from.word()?;
                        found += 1;
                        continue;
                    }
                    if field.flag.is_some_and(|(place, bit)| flags[place] >> bit & 1 == 0) {
                        continue;
                    }
                    out.insert(field.name.clone(), self.value(&field.kind, from, depth + 1)?);
                }
                Value::Object(out)
            }
        })
    }

    fn list(&self, inner: &Kind, from: &mut Reader, depth: usize) -> Result<Value, String> {
        let count = from.word()? as usize;
        if count > from.data.len() {
            return Err("a list is longer than the answer".into());
        }
        (0..count).map(|_| self.value(inner, from, depth + 1)).collect::<Result<Vec<Value>, String>>().map(Value::Array)
    }
}
