// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{Kind, Schema};
use base64::Engine;
use crate::constants::methods::{DEEPEST_OBJECT, MENDED_BYTES, MENDING_TRIES, UNREADABLE};
use crate::constants::telegram::{FLAG_FIELDS, NO, VECTOR, YES};
use serde_json::{json, Map, Number, Value};

const ANY: &Kind = &Kind::Query;

struct Open<'a> {
    start: usize,
    kind: &'a Kind,
    is_last: bool,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    open: Vec<Open<'a>>,
    skips: &'a [(usize, usize)],
}

struct Broken<'a> {
    text: String,
    at: usize,
    open: Vec<Open<'a>>,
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
        self.attempt(kind, data, &[]).map_err(|broken| broken.text)
    }

    fn attempt<'a>(&'a self, kind: &'a Kind, data: &'a [u8], skips: &'a [(usize, usize)]) -> Result<Value, Broken<'a>> {
        let mut from = Reader { data, at: 0, open: Vec::new(), skips };
        let out = self.value(kind, &mut from, 0).and_then(|out| match data.len() - from.at {
            0 => Ok(out),
            more => Err(format!("{more} bytes too many in the answer")),
        });
        out.map_err(|text| Broken { text, at: from.at, open: from.open })
    }

    pub fn read_readable(&self, kind: &Kind, data: &[u8]) -> Result<Value, String> {
        let broken = match self.attempt(kind, data, &[]) {
            Ok(out) => return Ok(out),
            Err(broken) => broken,
        };
        let mut tries = (MENDED_BYTES / data.len().max(1)).min(MENDING_TRIES);
        match self.mend(kind, data, &[], &broken, &mut tries) {
            Some(out) => {
                crate::warning!("A part of what Telegram sent cannot be read ({}). It is left out, the rest is used.", broken.text);
                Ok(out)
            }
            None => Err(broken.text),
        }
    }

    fn mend(&self, kind: &Kind, data: &[u8], skips: &[(usize, usize)], broken: &Broken, tries: &mut usize) -> Option<Value> {
        for open in broken.open.iter().rev() {
            for next in (broken.at.next_multiple_of(4).max(open.start + 4)..=data.len()).step_by(4) {
                if !self.may_go_on(data, next, open) {
                    continue;
                }
                *tries = tries.checked_sub(1)?;
                let skips = [skips, &[(open.start, next)]].concat();
                let found = match self.attempt(kind, data, &skips) {
                    Ok(out) => Some(out),
                    Err(later) if later.open.last().is_some_and(|o| o.start >= next) => self.mend(kind, data, &skips, &later, tries),
                    Err(_) => None,
                };
                if found.is_some() {
                    return found;
                }
            }
        }
        None
    }

    fn may_go_on(&self, data: &[u8], at: usize, open: &Open) -> bool {
        let known = |word: u32| self.by_id.get(&word);
        match data.get(at..at + 4).and_then(|word| word.try_into().ok()).map(u32::from_le_bytes) {
            None => open.is_last,
            Some(word) if open.is_last => word == VECTOR || known(word).is_some() || data.len() - at <= 16,
            Some(word) => known(word).is_some_and(|def| *open.kind == Kind::Query || def.gives == *open.kind),
        }
    }

    fn readable_part<'a>(&'a self, from: &mut Reader<'a>, depth: usize) -> Option<Value> {
        let id = from.word().ok()?;
        let def = self.by_id.get(&id)?;
        let is_message = def.name.starts_with("message");
        if !is_message && !def.name.starts_with("update") {
            return None;
        }
        let mut out = Map::new();
        out.insert("_".into(), Value::from(&*def.name));
        let (mut flags, mut found) = ([0u32; FLAG_FIELDS], 0);
        for field in &def.fields {
            if field.kind == Kind::Flags {
                flags[found] = from.word().ok()?;
                found += 1;
                continue;
            }
            if field.flag.is_some_and(|(place, bit)| flags[place] >> bit & 1 == 0) {
                continue;
            }
            let start = from.at;
            if let Ok(value) = self.value(&field.kind, from, depth + 1) {
                out.insert(field.name.clone(), value);
                continue;
            }
            from.at = start;
            let part = match (&*def.name, field.name.as_str()) {
                ("message", "media") => Some(json!({ "_": "messageMediaUnsupported" })),
                ("messageService", "action") => Some(json!({ "_": "messageActionUnsupported" })),
                _ if matches!(field.kind, Kind::Object(_)) => self.readable_part(from, depth + 1),
                _ => None,
            };
            if let Some(part) = part {
                out.insert(field.name.clone(), part);
            }
            break;
        }
        if is_message && !out.contains_key("date") {
            out.insert("_".into(), "messageEmpty".into());
        }
        out.insert(UNREADABLE.into(), true.into());
        (!is_message || out.contains_key("id")).then_some(Value::Object(out))
    }

    #[cfg(feature = "fake")]
    pub fn read_object(&self, data: &[u8]) -> Result<Value, String> {
        self.read(&Kind::Query, data)
    }

    fn value<'a>(&'a self, kind: &'a Kind, from: &mut Reader<'a>, depth: usize) -> Result<Value, String> {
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
                    VECTOR => return self.list(ANY, from, depth),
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

    fn list<'a>(&'a self, inner: &'a Kind, from: &mut Reader<'a>, depth: usize) -> Result<Value, String> {
        let count = from.word()? as usize;
        if count > from.data.len() {
            return Err("a list is longer than the answer".into());
        }
        let mut out = Vec::with_capacity(count.min(from.data.len() / 4));
        for left in (0..count).rev() {
            let start = from.at;
            if let Some((_, next)) = from.skips.iter().find(|(skipped, _)| *skipped == start) {
                let open = from.open.len();
                out.extend(self.readable_part(from, depth + 1));
                from.open.truncate(open);
                from.at = *next;
                continue;
            }
            from.open.push(Open { start, kind: inner, is_last: left == 0 });
            out.push(self.value(inner, from, depth + 1)?);
            from.open.pop();
        }
        Ok(Value::Array(out))
    }
}
