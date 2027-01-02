// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::reply::replied;
use crate::accounts::peers::Peers;
use crate::constants::updates::{CONTENTS_KEPT, GONE_KEPT, MESSAGES_KEPT, MESSAGE_BYTES_KEPT, POLLS_KEPT, REFERENCES_KEPT, REPLIED_MARK};
use crate::utils::kept::Kept;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

const MIX: u64 = 0x9e37_79b9_7f4a_7c15;

#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u64(&mut self, word: u64) {
        let wide = u128::from((self.0.rotate_left(23) ^ word).wrapping_add(MIX)) * u128::from(MIX);
        self.0 = wide as u64 ^ (wide >> 64) as u64;
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

fn is_around(name: &str) -> bool {
    matches!(
        name,
        "chat"
            | "outgoing"
            | "from"
            | "sender_chat"
            | "sender_business_bot"
            | "sender_tag"
            | "via_bot"
            | "date"
            | "edit_date"
            | "edit_hidden"
            | "reactions"
            | "views"
            | "forwards"
            | "reply_to_message"
            | "forward_origin"
            | "author_signature"
            | "sender_boost_count"
            | "is_mentioned"
            | "has_protected_content"
            | "direct_messages_topic"
            | "web_page"
            | "link_preview_options"
    )
}

fn is_changing(name: &str) -> bool {
    matches!(name, "file_id" | "thumbnail" | "voter_count" | "total_voter_count" | "chosen_option_ids" | "correct_option_ids" | "explanation" | "explanation_entities")
}

fn feed(value: &Value, is_left_out: fn(&str) -> bool, into: &mut Quick) {
    match value {
        Value::Object(all) => {
            for (name, value) in all.iter().filter(|(name, _)| !is_left_out(name)) {
                name.hash(into);
                feed(value, is_changing, into);
            }
            into.write_u8(1);
        }
        Value::Array(all) => {
            all.iter().for_each(|one| feed(one, is_left_out, into));
            into.write_u8(2);
        }
        Value::String(text) => text.hash(into),
        Value::Number(number) => number.hash(into),
        Value::Bool(yes) => yes.hash(into),
        Value::Null => into.write_u8(3),
    }
}

fn place_of(chat: i64, message: i64) -> u32 {
    let mut out = Quick::default();
    (chat, message).hash(&mut out);
    out.finish() as u32
}

pub struct Recent {
    all: HashMap<(i64, i64), Box<str>>,
    bytes: usize,
    order: VecDeque<(i64, i64)>,
    references: HashMap<i64, Box<[u8]>>,
    learned: VecDeque<i64>,
    polls: Kept<i64, Box<str>>,
    gone: Kept<(i64, i64), ()>,
    contents: HashMap<u32, u32>,
    noted: VecDeque<u32>,
}

impl Default for Recent {
    fn default() -> Self {
        Recent {
            all: HashMap::new(),
            bytes: 0,
            order: VecDeque::new(),
            references: HashMap::new(),
            learned: VecDeque::new(),
            polls: Kept::new(POLLS_KEPT.0, POLLS_KEPT.1),
            gone: Kept::new(GONE_KEPT.0, GONE_KEPT.1),
            contents: HashMap::new(),
            noted: VecDeque::new(),
        }
    }
}

impl Recent {
    pub fn counts(&self) -> [(&'static str, usize); 5] {
        [("messages", self.all.len()), ("file references", self.references.len()), ("message contents", self.contents.len()), ("polls", self.polls.len()), ("missing messages", self.gone.len())]
    }

    pub fn tidy(&mut self) {
        self.polls.tidy();
        self.gone.tidy();
    }

    pub fn is_gone(&self, chat: i64, message: i64) -> bool {
        self.gone.get(&(chat, message)).is_some()
    }

    pub fn is_missing(&mut self, chat: i64, message: i64) {
        self.gone.put((chat, message), ());
    }

    pub fn reference(&self, file: i64) -> Option<Vec<u8>> {
        self.references.get(&file).map(|r| r.to_vec())
    }

    pub fn learn(&mut self, file: i64, reference: Vec<u8>) {
        if self.references.insert(file, reference.into()).is_none() {
            self.learned.push_back(file);
            if self.learned.len() > REFERENCES_KEPT {
                self.learned.pop_front().map(|old| self.references.remove(&old));
            }
        }
    }

    pub fn message(&self, chat: i64, message: i64) -> Option<Value> {
        self.stored(chat, message).map(|(message, _)| message)
    }

    pub fn content(&self, chat: i64, message: i64) -> Option<u32> {
        self.contents.get(&place_of(chat, message)).copied()
    }

    fn note(&mut self, place: u32, message: &Value) {
        let mut content = Quick::default();
        feed(message, is_around, &mut content);
        if self.contents.insert(place, content.finish() as u32).is_none() {
            self.noted.push_back(place);
            if self.noted.len() > CONTENTS_KEPT {
                self.noted.pop_front().map(|old| self.contents.remove(&old));
            }
        }
    }

    fn stored(&self, chat: i64, message: i64) -> Option<(Value, Option<i64>)> {
        let mut found: Value = self.all.get(&(chat, message)).and_then(|text| serde_json::from_str(text).ok())?;
        let reply = found.as_object_mut().and_then(|m| m.remove(REPLIED_MARK)).and_then(|id| id.as_i64());
        Some((found, reply))
    }

    pub fn whole(&self, chat: i64, message: i64, peers: &Peers) -> Value {
        match self.stored(chat, message) {
            Some((mut found, Some(reply))) => {
                found["reply_to_message"] = replied(reply, chat, peers, self);
                found
            }
            Some((found, None)) => found,
            None => replied(message, chat, peers, self),
        }
    }

    pub fn knows(&self, chat: i64, message: i64) -> bool {
        self.all.contains_key(&(chat, message))
    }

    pub fn poll(&mut self, news: &Value) -> Value {
        let id = news["poll_id"].as_i64().or(news["poll"]["id"].as_i64()).unwrap_or(0);
        let mut whole = self.polls.remove(&id).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_else(|| json!({ "poll": { "id": id }, "results": {} }));
        if news["poll"].is_object() {
            whole["poll"] = news["poll"].clone();
        }
        let mut results = news["results"].clone();
        if results["min"] == true {
            for row in results["results"].as_array_mut().into_iter().flatten() {
                let old = whole["results"]["results"].as_array().and_then(|all| all.iter().find(|r| r["option"] == row["option"]));
                for name in ["chosen", "correct"] {
                    if old.is_some_and(|r| r[name] == true) {
                        row[name] = true.into();
                    }
                }
            }
        }
        whole["results"] = results;
        self.polls.put(id, whole.to_string().into());
        whole
    }

    pub fn put(&mut self, chat: i64, message: &Value) {
        let key = (chat, message["message_id"].as_i64().unwrap_or(0));
        self.note(place_of(key.0, key.1), message);
        let short = match message.as_object().filter(|m| m.contains_key("reply_to_message")) {
            Some(all) => {
                let mut short: Map<_, _> = all.iter().filter(|(name, _)| *name != "reply_to_message").map(|(name, value)| (name.clone(), value.clone())).collect();
                short.insert(REPLIED_MARK.into(), message["reply_to_message"]["message_id"].clone());
                Value::Object(short).to_string()
            }
            None => message.to_string(),
        };
        let short = short.into_boxed_str();
        self.bytes += short.len();
        match self.all.insert(key, short) {
            Some(old) => self.bytes -= old.len(),
            None => self.order.push_back(key),
        }
        while self.order.len() > MESSAGES_KEPT || self.bytes > MESSAGE_BYTES_KEPT {
            let Some(old) = self.order.pop_front() else { break };
            self.bytes -= self.all.remove(&old).map_or(0, |t| t.len());
        }
    }
}
