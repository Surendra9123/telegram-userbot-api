// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::message::{add_media, origin};
use super::recent::Recent;
use super::{blocks, Out};
use crate::accounts::peers::{chat_id_of, Peers};
use crate::files::id::Place;
use crate::text::from_telegram;
use serde_json::{json, Map, Value};

pub fn replied(id: i64, chat: i64, peers: &Peers, recent: &Recent) -> Value {
    recent.message(chat, id).unwrap_or_else(|| json!({ "message_id": id, "chat": peers.chat(chat), "date": 0 }))
}

pub fn add_reply(out: &mut Out, reply: &Value, chat: i64, peers: &Peers, place: Place, recent: &mut Recent) {
    if reply["_"] == "messageReplyStoryHeader" {
        out.put("reply_to_story", json!({ "chat": chat_id_of(&reply["peer"]).map(|id| peers.chat(id)), "id": reply["story_id"] }));
        return;
    }
    let to = reply["reply_to_msg_id"].as_i64();
    out.copy("reply_to_checklist_task_id", reply, "todo_item_id");
    out.copy("reply_to_poll_option_id", reply, "poll_option");
    if let Some(id) = to.filter(|_| reply["reply_to_ephemeral"] == true) {
        out.put("reply_to_message", json!({ "message_id": 0, "ephemeral_message_id": id, "chat": peers.chat(chat), "date": 0 }));
        return;
    }
    if reply["forum_topic"] == true {
        out.put("is_topic_message", true);
    }
    if let Some(thread) = reply["reply_to_top_id"].as_i64().or(to.filter(|_| reply["forum_topic"] == true)) {
        out.put("message_thread_id", thread);
    }
    let elsewhere = chat_id_of(&reply["reply_to_peer_id"]).filter(|id| *id != chat);
    if elsewhere.is_some() || reply.get("reply_from").is_some() {
        let mut far = Out(Map::new());
        far.put("origin", origin(&reply["reply_from"], peers));
        if let Some(id) = elsewhere {
            far.put("chat", peers.chat(id));
            far.copy("message_id", reply, "reply_to_msg_id");
        }
        add_media(&mut far, &reply["reply_media"], place, peers, recent);
        out.put("external_reply", far.0);
    } else if let Some(id) = to.filter(|_| reply["forum_topic"] != true || reply["reply_to_top_id"].is_i64()) {
        out.put("reply_to_message", replied(id, chat, peers, recent));
    }
    if reply["quote_text"].as_str().is_some_and(|t| !t.is_empty()) {
        let mut quote = Out(Map::new());
        quote.copy("text", reply, "quote_text");
        if reply["quote_entities"].is_array() {
            quote.put("entities", from_telegram(&reply["quote_entities"], peers));
        }
        quote.put("position", reply["quote_offset"].as_i64().unwrap_or(0));
        if reply["quote"] == true {
            quote.put("is_manual", true);
        }
        if reply["quote_rich"].is_array() {
            quote.put("rich_texts", blocks::quoted(&reply["quote_rich"], peers));
        }
        out.put("quote", quote.0);
    }
}
