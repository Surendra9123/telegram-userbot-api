// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod blocks;
pub mod button;
pub mod crypto;
pub mod file;
pub mod gift;
pub mod message;
pub mod poll;
pub mod query;
pub mod recent;
pub mod reply;
pub mod service;
pub mod story;

use crate::accounts::peers::Peers;
use serde_json::{json, Map, Value};

pub struct Out(Map<String, Value>);

impl Out {
    fn put(&mut self, name: &str, value: impl Into<Value>) {
        self.0.insert(name.into(), value.into());
    }

    fn copy(&mut self, name: &str, from: &Value, there: &str) {
        if let Some(value) = from.get(there).filter(|v| v.as_str() != Some("")) {
            self.put(name, value.clone());
        }
    }
}

pub fn rounded(value: &Value) -> Value {
    value.as_f64().map_or(0, |n| n.round() as i64).into()
}

pub fn who(out: &mut Value, id: i64, peers: &Peers, names: [&str; 2]) {
    if id > 0 {
        out[names[0]] = peers.user(id);
    } else if id < 0 {
        out[names[1]] = peers.chat(id);
    }
}

pub fn status(out: &mut Value, status: &Value) {
    out["status"] = match status["_"].as_str().unwrap_or("") {
        "userStatusOnline" => {
            out["next_offline_date"] = status["expires"].clone();
            "online"
        }
        "userStatusOffline" => {
            out["last_online_date"] = status["was_online"].clone();
            "offline"
        }
        "userStatusRecently" => "recently",
        "userStatusLastWeek" => "last_week",
        "userStatusLastMonth" => "last_month",
        _ => "long_ago",
    }
    .into();
}

pub fn reaction(reaction: &Value) -> Value {
    match reaction["_"].as_str() {
        Some("reactionEmoji") => json!({ "type": "emoji", "emoji": reaction["emoticon"] }),
        Some("reactionCustomEmoji") => json!({ "type": "custom_emoji", "custom_emoji_id": reaction["document_id"].to_string() }),
        _ => json!({ "type": "paid" }),
    }
}

pub fn reactions(all: &Value) -> Value {
    let one = |r: &Value| {
        let mut out = json!({ "type": reaction(&r["reaction"]), "total_count": r["count"] });
        if r["chosen_order"].is_i64() {
            out["is_chosen"] = true.into();
        }
        out
    };
    all["results"].as_array().into_iter().flatten().map(one).collect()
}
