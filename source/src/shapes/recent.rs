// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::reply::replied;
use crate::accounts::peers::Peers;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};

const REMEMBERED: usize = 5000;
const REMEMBERED_BYTES: usize = 256 << 10;
const REFERENCES: usize = 5000;
const POLLS: usize = 500;
const REPLIED: &str = "replied";

#[derive(Default)]
pub struct Recent {
    all: HashMap<(i64, i64), Box<str>>,
    bytes: usize,
    order: VecDeque<(i64, i64)>,
    references: HashMap<i64, Box<[u8]>>,
    learned: VecDeque<i64>,
    polls: HashMap<i64, Box<str>>,
}

impl Recent {
    pub fn reference(&self, file: i64) -> Option<Vec<u8>> {
        self.references.get(&file).map(|r| r.to_vec())
    }

    pub fn learn(&mut self, file: i64, reference: Vec<u8>) {
        if self.references.insert(file, reference.into()).is_none() {
            self.learned.push_back(file);
            if self.learned.len() > REFERENCES {
                self.learned.pop_front().map(|old| self.references.remove(&old));
            }
        }
    }

    pub fn message(&self, chat: i64, message: i64) -> Option<Value> {
        self.stored(chat, message).map(|(message, _)| message)
    }

    fn stored(&self, chat: i64, message: i64) -> Option<(Value, Option<i64>)> {
        let mut found: Value = self.all.get(&(chat, message)).and_then(|text| serde_json::from_str(text).ok())?;
        let reply = found.as_object_mut().and_then(|m| m.remove(REPLIED)).and_then(|id| id.as_i64());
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
        if self.polls.len() >= POLLS {
            self.polls.clear();
        }
        self.polls.insert(id, whole.to_string().into());
        whole
    }

    pub fn put(&mut self, chat: i64, message: &Value) {
        let key = (chat, message["message_id"].as_i64().unwrap_or(0));
        let mut short = message.clone();
        if let Some(m) = short.as_object_mut() {
            if let Some(reply) = m.remove("reply_to_message") {
                m.insert(REPLIED.into(), reply["message_id"].clone());
            }
        }
        let short = short.to_string().into_boxed_str();
        self.bytes += short.len();
        match self.all.insert(key, short) {
            Some(old) => self.bytes -= old.len(),
            None => self.order.push_back(key),
        }
        while self.order.len() > REMEMBERED || self.bytes > REMEMBERED_BYTES {
            let Some(old) = self.order.pop_front() else { break };
            self.bytes -= self.all.remove(&old).map_or(0, |t| t.len());
        }
    }
}
