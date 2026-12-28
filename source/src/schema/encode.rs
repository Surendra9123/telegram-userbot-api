// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{Def, Kind, Schema, FLAG_FIELDS, NO, VECTOR, YES};
use crate::engine::put_bytes;
use crate::engine::session;
use crate::util;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, STANDARD, URL_SAFE};
use base64::engine::DecodePaddingMode;
use base64::{alphabet, Engine};
use serde_json::{Map, Value};
use std::rc::Rc;

const DEEPEST: usize = 100;
const REPEATABLE: [&str; 47] = [
    "account.updateProfile",
    "account.updateNotifySettings",
    "account.updateStatus",
    "channels.deleteHistory",
    "channels.deleteMessages",
    "channels.editAdmin",
    "channels.editBanned",
    "channels.editTitle",
    "channels.joinChannel",
    "channels.leaveChannel",
    "channels.readHistory",
    "channels.readMessageContents",
    "channels.toggleSlowMode",
    "channels.updateUsername",
    "contacts.block",
    "contacts.unblock",
    "folders.editPeerFolders",
    "messages.deleteHistory",
    "messages.deleteMessages",
    "messages.deleteScheduledMessages",
    "messages.editChatAbout",
    "messages.editChatAdmin",
    "messages.editChatDefaultBannedRights",
    "messages.editChatTitle",
    "messages.editExportedChatInvite",
    "messages.editForumTopic",
    "messages.editMessage",
    "messages.hideChatJoinRequest",
    "messages.markDialogUnread",
    "messages.readHistory",
    "messages.readMentions",
    "messages.readReactions",
    "messages.saveDefaultSendAs",
    "messages.saveDraft",
    "messages.sendMultiMedia",
    "messages.sendReaction",
    "messages.sendVote",
    "messages.setHistoryTTL",
    "messages.setTyping",
    "messages.toggleDialogPin",
    "messages.toggleNoForwards",
    "messages.translateText",
    "messages.unpinAllMessages",
    "messages.updatePinnedMessage",
    "messages.uploadMedia",
    "upload.saveBigFilePart",
    "upload.saveFilePart",
];
const ONLY_ONCE: [&str; 1] = ["messages.getBotCallbackAnswer"];
const READS: [&str; 4] = ["get", "search", "resolve", "check"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Peer,
    User,
    Channel,
}

#[derive(Debug)]
pub enum Trouble {
    Wrong(String),
    Unknown(String),
}

impl From<String> for Trouble {
    fn from(text: String) -> Self {
        Trouble::Wrong(text)
    }
}

pub trait Book {
    fn find(&self, who: &Value, side: Side) -> Result<Value, Trouble>;
}

struct Nobody;

impl Book for Nobody {
    fn find(&self, _: &Value, _: Side) -> Result<Value, Trouble> {
        Err(Trouble::Wrong("no chat is possible here".into()))
    }
}

pub fn from_base64(text: &str) -> Option<Vec<u8>> {
    let config = GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
    let other = if text.contains(['-', '_']) { alphabet::URL_SAFE } else { alphabet::STANDARD };
    GeneralPurpose::new(&other, config).decode(text.trim()).ok().or_else(|| STANDARD.decode(text).ok()).or_else(|| URL_SAFE.decode(text).ok())
}

pub fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 9e15).map(|f| f as i64)),
        Value::String(s) => s.trim().parse().ok(),
        Value::Bool(b) => Some(*b as i64),
        _ => None,
    }
}

pub fn truth(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|n| n != 0),
        Value::String(s) => match s.to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" | "t" | "y" => Some(true),
            "false" | "no" | "0" | "f" | "n" | "" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn short_name(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

fn only_reads(def: &Def) -> bool {
    !def.name.starts_with("auth.") && READS.iter().any(|r| short_name(&def.name).starts_with(r))
}

struct Writer<'a> {
    schema: &'a Schema,
    book: &'a dyn Book,
    relaxed: bool,
}

impl Schema {
    pub fn write_method(&self, name: &str, given: &Value, book: &dyn Book) -> Result<(Rc<Def>, Vec<u8>), Trouble> {
        let def = self.method(name).ok_or_else(|| format!("method {name} is not in Telegram's list (layer {})", self.layer))?;
        let mut out = Vec::with_capacity(128);
        Writer { schema: self, book, relaxed: only_reads(def) }.fields(def, given, &mut out, 0)?;
        Ok((def.clone(), out))
    }

    pub fn write_type(&self, ty: &str, given: &Value) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(128);
        let wrong = |what: &str| Trouble::Wrong(format!("{ty} must be {what}"));
        match (Writer { schema: self, book: &Nobody, relaxed: false }).object(ty, given, &mut out, 0, &wrong) {
            Ok(()) => Ok(out),
            Err(Trouble::Wrong(text) | Trouble::Unknown(text)) => Err(text),
        }
    }

    #[cfg(feature = "fake")]
    pub fn write_any(&self, def: &Def, given: &Value, book: &dyn Book) -> Result<Vec<u8>, Trouble> {
        let mut out = Vec::new();
        Writer { schema: self, book, relaxed: false }.fields(def, given, &mut out, 0)?;
        Ok(out)
    }

    pub fn kind_of(&self, def: &Def) -> session::Kind {
        if ONLY_ONCE.contains(&&*def.name) {
            session::Kind::Once
        } else if only_reads(def) {
            session::Kind::Read
        } else if REPEATABLE.contains(&&*def.name) || def.fields.iter().any(|f| f.name == "random_id") {
            session::Kind::Numbered
        } else {
            session::Kind::Once
        }
    }
}

impl Writer<'_> {
    fn fields(&self, def: &Def, given: &Value, out: &mut Vec<u8>, depth: usize) -> Result<(), Trouble> {
        if depth > DEEPEST {
            return Err(Trouble::Wrong("the parameters are nested too deeply".into()));
        }
        let none = Map::new();
        let given = given.as_object().unwrap_or(&none);
        if let Some(odd) = given.keys().find(|k| *k != "_" && !def.fields.iter().any(|f| f.name == **k && f.kind != Kind::Flags)) {
            return Err(Trouble::Wrong(format!("{} has no parameter {odd}", def.name)));
        }
        let get = |name: &str| given.get(name).filter(|v| !v.is_null());
        let mut flags = [0u32; FLAG_FIELDS];
        for field in &def.fields {
            let Some((place, bit)) = field.flag else { continue };
            let Some(value) = get(&field.name) else { continue };
            if field.kind != Kind::True || truth(value).ok_or_else(|| self.wrong(def, &field.name, "true or false"))? {
                flags[place] |= 1 << bit;
            }
        }
        out.extend_from_slice(&def.id.to_le_bytes());
        let mut found = 0;
        for field in &def.fields {
            if field.kind == Kind::Flags {
                out.extend_from_slice(&flags[found].to_le_bytes());
                found += 1;
                continue;
            }
            if field.kind == Kind::True || field.flag.is_some_and(|(place, bit)| flags[place] >> bit & 1 == 0) {
                continue;
            }
            match get(&field.name) {
                Some(value) => self.value(&field.kind, value, out, depth, &|what| self.wrong(def, &field.name, what))?,
                None => {
                    let value = self.usual(&field.name, &field.kind, given, depth).ok_or_else(|| format!("parameter {} is missing in {}", field.name, def.name))?;
                    self.value(&field.kind, &value, out, depth, &|what| self.wrong(def, &field.name, what))?;
                }
            }
        }
        Ok(())
    }

    fn wrong(&self, def: &Def, field: &str, what: &str) -> Trouble {
        Trouble::Wrong(format!("parameter {field} in {} must be {what}", def.name))
    }

    fn usual(&self, name: &str, kind: &Kind, given: &Map<String, Value>, depth: usize) -> Option<Value> {
        match (name, kind) {
            ("random_id", Kind::Long) => return Some(Value::from(util::random_id())),
            ("random_id", Kind::List(_)) => {
                let count = given.get("id")?.as_array()?.len();
                return Some((0..count).map(|_| util::random_id()).collect());
            }
            ("hash", Kind::Long | Kind::Int) if self.relaxed || depth > 0 => return Some(Value::from(0)),
            _ => {}
        }
        if !self.relaxed || depth > 0 {
            return None;
        }
        let edge = ["offset", "max", "min", "add"].iter().any(|n| name.starts_with(n));
        match kind {
            Kind::Int if name == "limit" => Some(Value::from(100)),
            Kind::Int | Kind::Long if edge || !name.ends_with("id") => Some(Value::from(0)),
            Kind::Text if name == "q" || edge => Some(Value::from("")),
            Kind::Object(ty) if &**ty == "InputPeer" && name.starts_with("offset") => Some(Value::from("inputPeerEmpty")),
            Kind::Object(ty) if &**ty == "MessagesFilter" => Some(Value::from("inputMessagesFilterEmpty")),
            _ => None,
        }
    }

    fn value(&self, kind: &Kind, value: &Value, out: &mut Vec<u8>, depth: usize, wrong: &dyn Fn(&str) -> Trouble) -> Result<(), Trouble> {
        let nested = matches!(kind, Kind::List(_) | Kind::Object(_) | Kind::Query);
        match value.as_str().filter(|s| nested && s.starts_with(['{', '['])).and_then(|s| serde_json::from_str(s).ok()) {
            Some(whole) => self.one_value(kind, &whole, out, depth, wrong),
            None => self.one_value(kind, value, out, depth, wrong),
        }
    }

    fn one_value(&self, kind: &Kind, value: &Value, out: &mut Vec<u8>, depth: usize, wrong: &dyn Fn(&str) -> Trouble) -> Result<(), Trouble> {
        match kind {
            Kind::Flags | Kind::True => {}
            Kind::Bool => out.extend_from_slice(&if truth(value).ok_or_else(|| wrong("true or false"))? { YES } else { NO }.to_le_bytes()),
            Kind::Int => {
                let n = number(value).ok_or_else(|| wrong("a whole number"))?;
                let n = i32::try_from(n).map_err(|_| wrong("a whole number with at most 32 bits"))?;
                out.extend_from_slice(&n.to_le_bytes());
            }
            Kind::Long => out.extend_from_slice(&number(value).ok_or_else(|| wrong("a whole number"))?.to_le_bytes()),
            Kind::Double => {
                let n = value.as_f64().or_else(|| value.as_str()?.trim().parse().ok()).ok_or_else(|| wrong("a number"))?;
                out.extend_from_slice(&n.to_le_bytes());
            }
            Kind::Text => match value {
                Value::String(s) => put_bytes(out, s.as_bytes()),
                Value::Number(n) => put_bytes(out, n.to_string().as_bytes()),
                _ => return Err(wrong("text")),
            },
            Kind::Bytes => put_bytes(out, &value.as_str().and_then(from_base64).ok_or_else(|| wrong("bytes in base64"))?),
            Kind::Wide(n) => {
                let bytes = value.as_str().and_then(from_base64).filter(|b| b.len() == *n);
                out.extend_from_slice(&bytes.ok_or_else(|| wrong(&format!("{n} bytes in base64")))?);
            }
            Kind::List(inner) => {
                let list = value.as_array().ok_or_else(|| wrong("a list"))?;
                out.extend_from_slice(&VECTOR.to_le_bytes());
                out.extend_from_slice(&(list.len() as u32).to_le_bytes());
                list.iter().try_for_each(|v| self.value(inner, v, out, depth + 1, wrong))?;
            }
            Kind::Query => {
                let name = value.get("_").and_then(Value::as_str).ok_or_else(|| wrong("a method with its name in \"_\""))?;
                let def = self.schema.method(name).ok_or_else(|| wrong(&format!("a method of Telegram, not {name}")))?;
                self.fields(def, value, out, depth + 1)?;
            }
            Kind::Object(ty) => self.object(ty, value, out, depth, wrong)?,
        }
        Ok(())
    }

    fn object(&self, ty: &str, value: &Value, out: &mut Vec<u8>, depth: usize, wrong: &dyn Fn(&str) -> Trouble) -> Result<(), Trouble> {
        let choices = self.schema.of_type.get(ty).map(Vec::as_slice).unwrap_or_default();
        let named = value.get("_").and_then(Value::as_str).or(value.as_str());
        if let Some(def) = choices.iter().find(|d| Some(&*d.name) == named) {
            return self.fields(def, value, out, depth + 1);
        }
        let side = match ty {
            "InputPeer" => Some(Side::Peer),
            "InputUser" => Some(Side::User),
            "InputChannel" => Some(Side::Channel),
            _ => None,
        };
        if let Some(side) = side {
            let found = self.book.find(value, side)?;
            let def = choices.iter().find(|d| found["_"] == *d.name).ok_or_else(|| wrong("a chat"))?;
            return self.fields(def, &found, out, depth + 1);
        }
        if let ("InputMessage", Some(id)) = (ty, number(value)) {
            let def = &self.schema.by_name["inputMessageID"];
            return self.fields(def, &serde_json::json!({ "id": id }), out, depth + 1);
        }
        match (named, choices) {
            (None, [only]) if value.is_object() => self.fields(only, value, out, depth + 1),
            _ => {
                let mut names: Vec<&str> = choices.iter().take(6).map(|d| &*d.name).collect();
                if choices.len() > names.len() {
                    names.push("…");
                }
                Err(wrong(&format!("an object of type {ty} with \"_\" set to one of: {}", names.join(", "))))
            }
        }
    }
}
