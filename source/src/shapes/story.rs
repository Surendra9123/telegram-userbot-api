// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::file::{media, references};
use super::recent::Recent;
use super::{reaction, reactions, who};
use crate::accounts::peers::{chat_id_of, Peers};
use crate::constants::files::FROM_STORY;
use crate::files::id::Place;
use crate::text::from_telegram;
use serde_json::{json, Value};

pub fn story(item: &Value, chat: i64, peers: &Peers, recent: &mut Recent) -> Value {
    let mut out = json!({ "story_id": item["id"], "chat": peers.chat(chat) });
    for (name, there) in [("date", "date"), ("expire_date", "expire_date")] {
        if item[there].is_i64() {
            out[name] = item[there].clone();
        }
    }
    let flags = [
        ("outgoing", item["out"] == true),
        ("is_deleted", item["_"] == "storyItemDeleted"),
        ("is_skipped", item["_"] == "storyItemSkipped"),
        ("is_pinned", item["pinned"] == true),
        ("is_edited", item["edited"] == true),
        ("is_for_close_friends", item["close_friends"] == true),
        ("has_protected_content", item["noforwards"] == true),
    ];
    for (name, _) in flags.into_iter().filter(|f| f.1) {
        out[name] = true.into();
    }
    if item["_"] != "storyItem" {
        return out;
    }
    if let Some(from) = chat_id_of(&item["from_id"]) {
        who(&mut out, from, peers, ["from", "sender_chat"]);
    }
    references(&item["media"]).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
    let place = Place { account: peers.me, chat, message: item["id"].as_i64().unwrap_or(0), from: FROM_STORY };
    media(&item["media"], place).into_iter().for_each(|(name, value)| out[name] = value);
    if item["caption"].as_str().is_some_and(|c| !c.is_empty()) {
        out["caption"] = item["caption"].clone();
        if item["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out["caption_entities"] = from_telegram(&item["entities"], peers);
        }
    }
    let views = &item["views"];
    for (name, there) in [("views", "views_count"), ("forwards", "forwards_count"), ("reaction_count", "reactions_count")] {
        if views[there].is_i64() {
            out[name] = views[there].clone();
        }
    }
    if views["reactions"].is_array() {
        out["reactions"] = reactions(&json!({ "results": views["reactions"] }));
    }
    if item["sent_reaction"].is_object() {
        out["my_reaction"] = reaction(&item["sent_reaction"]);
    }
    out
}
