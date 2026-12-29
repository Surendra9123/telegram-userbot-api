// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::describe;
use super::text::from_telegram;
use crate::accounts::peers::{chat_id_of, Peers};
use crate::files::id::Place;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};

const REMEMBERED: usize = 5000;
const REMEMBERED_BYTES: usize = 256 << 10;
const REFERENCES: usize = 5000;
const POLLS: usize = 500;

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

    fn message(&self, chat: i64, message: i64) -> Option<Value> {
        self.all.get(&(chat, message)).and_then(|text| serde_json::from_str(text).ok())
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

    fn put(&mut self, chat: i64, message: &Value) {
        let key = (chat, message["message_id"].as_i64().unwrap_or(0));
        let mut short = message.clone();
        if let Some(m) = short.as_object_mut() {
            m.remove("reply_to_message");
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

struct Out(Map<String, Value>);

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

fn origin(from: &Value, peers: &Peers) -> Value {
    let mut out = Out(Map::new());
    let source = chat_id_of(&from["from_id"]);
    match source {
        Some(id) if id > 0 => {
            out.put("type", "user");
            out.put("sender_user", peers.user(id));
        }
        Some(id) if from["channel_post"].is_i64() => {
            out.put("type", "channel");
            out.put("chat", peers.chat(id));
            out.copy("message_id", from, "channel_post");
            out.copy("author_signature", from, "post_author");
        }
        Some(id) => {
            out.put("type", "chat");
            out.put("sender_chat", peers.chat(id));
            out.copy("author_signature", from, "post_author");
        }
        None => {
            out.put("type", "hidden_user");
            out.copy("sender_user_name", from, "from_name");
        }
    }
    out.copy("date", from, "date");
    Value::Object(out.0)
}

fn location(geo: &Value) -> Value {
    let mut out = json!({ "latitude": geo["lat"], "longitude": geo["long"] });
    if let Some(radius) = geo.get("accuracy_radius") {
        out["horizontal_accuracy"] = radius.clone();
    }
    out
}

fn add_media(out: &mut Out, media: &Value, place: Place, peers: &Peers, recent: &mut Recent) -> bool {
    let kind = match media["_"].as_str().unwrap_or("messageMediaEmpty") {
        "messageMediaEmpty" | "messageMediaWebPage" => return false,
        "messageMediaPhoto" | "messageMediaDocument" => {
            describe::references(media).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
            describe::media(media, place).into_iter().for_each(|(name, value)| out.put(name, value));
            return true;
        }
        "messageMediaGeo" => {
            out.put("location", location(&media["geo"]));
            "location"
        }
        "messageMediaGeoLive" => {
            let mut place = location(&media["geo"]);
            for (name, there) in [("live_period", "period"), ("heading", "heading"), ("proximity_alert_radius", "proximity_notification_radius")] {
                if media[there].is_i64() {
                    place[name] = media[there].clone();
                }
            }
            out.put("location", place);
            "location"
        }
        "messageMediaVenue" => {
            out.put("venue", json!({ "location": location(&media["geo"]), "title": media["title"], "address": media["address"] }));
            "venue"
        }
        "messageMediaContact" => {
            let mut contact = Out(Map::new());
            contact.copy("phone_number", media, "phone_number");
            contact.put("first_name", media["first_name"].clone());
            contact.copy("last_name", media, "last_name");
            contact.copy("vcard", media, "vcard");
            if media["user_id"].as_i64().is_some_and(|id| id != 0) {
                contact.copy("user_id", media, "user_id");
            }
            out.put("contact", contact.0);
            "contact"
        }
        "messageMediaDice" => {
            out.put("dice", json!({ "emoji": media["emoticon"], "value": media["value"] }));
            "dice"
        }
        "messageMediaPoll" => {
            out.put("poll", describe::poll(&recent.poll(media), peers));
            "poll"
        }
        "messageMediaGame" => "game",
        "messageMediaInvoice" => "invoice",
        "messageMediaStory" => "story",
        "messageMediaGiveaway" => "giveaway",
        "messageMediaGiveawayResults" => "giveaway_winners",
        "messageMediaPaidMedia" => {
            out.put("paid_media", describe::paid(media, place));
            "paid_media"
        }
        "messageMediaToDo" => {
            out.put("checklist", describe::checklist(media, peers));
            "checklist"
        }
        _ => "unsupported",
    };
    out.put("media_type", kind);
    true
}

fn add_preview(out: &mut Out, message: &Value) {
    let media = &message["media"];
    let above = message["invert_media"] == true;
    if media["_"] != "messageMediaWebPage" || !above && !["manual", "force_small_media", "force_large_media"].iter().any(|n| media[*n] == true) {
        return;
    }
    let mut about = Out(Map::new());
    about.copy("url", &media["webpage"], "url");
    for (name, on) in [("prefer_small_media", media["force_small_media"] == true), ("prefer_large_media", media["force_large_media"] == true), ("show_above_text", above)] {
        if on {
            about.put(name, true);
        }
    }
    out.put("link_preview_options", about.0);
}

fn add_action(out: &mut Out, message: &Value, chat: i64, sender: Option<i64>, peers: &Peers, recent: &Recent) {
    let action = &message["action"];
    let name = action["_"].as_str().unwrap_or("");
    let people = |ids: &mut dyn Iterator<Item = i64>| Value::from(ids.map(|id| peers.user(id)).collect::<Vec<_>>());
    match name {
        "messageActionChatAddUser" => out.put("new_chat_members", people(&mut action["users"].as_array().into_iter().flatten().filter_map(Value::as_i64))),
        "messageActionChatJoinedByLink" | "messageActionChatJoinedByRequest" => out.put("new_chat_members", people(&mut sender.into_iter())),
        "messageActionChatDeleteUser" => out.put("left_chat_member", peers.user(action["user_id"].as_i64().unwrap_or(0))),
        "messageActionChatEditTitle" => out.copy("new_chat_title", action, "title"),
        "messageActionChatDeletePhoto" => out.put("delete_chat_photo", true),
        "messageActionChatCreate" => out.put("group_chat_created", true),
        "messageActionChannelCreate" if message["post"] == true => out.put("channel_chat_created", true),
        "messageActionChannelCreate" => out.put("supergroup_chat_created", true),
        "messageActionChatMigrateTo" => out.put("migrate_to_chat_id", -crate::accounts::peers::CHANNEL_BASE - action["channel_id"].as_i64().unwrap_or(0)),
        "messageActionChannelMigrateFrom" => out.put("migrate_from_chat_id", -action["chat_id"].as_i64().unwrap_or(0)),
        "messageActionChatEditPhoto" => out.put("new_chat_photo", describe::photo(&action["photo"], Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() })),
        "messageActionSetMessagesTTL" => out.put("message_auto_delete_timer_changed", json!({ "message_auto_delete_time": action["period"] })),
        "messageActionTopicCreate" => out.put("forum_topic_created", super::topics::icon(action)),
        "messageActionTopicEdit" => {
            for (name, on, off) in [("closed", "forum_topic_closed", "forum_topic_reopened"), ("hidden", "general_forum_topic_hidden", "general_forum_topic_unhidden")] {
                if let Some(yes) = action[name].as_bool() {
                    out.put(if yes { on } else { off }, json!({}));
                }
            }
            if action["title"].is_string() || action["icon_emoji_id"].is_i64() {
                out.put("forum_topic_edited", super::topics::icon(action));
            }
        }
        "messageActionGroupCall" if action["duration"].is_i64() => out.put("video_chat_ended", json!({ "duration": action["duration"] })),
        "messageActionGroupCall" => out.put("video_chat_started", json!({})),
        "messageActionGroupCallScheduled" => out.put("video_chat_scheduled", json!({ "start_date": action["schedule_date"] })),
        "messageActionBoostApply" => out.put("boost_added", json!({ "boost_count": action["boosts"] })),
        "messageActionPinMessage" => out.put("pinned_message", replied(message["reply_to"]["reply_to_msg_id"].as_i64().unwrap_or(0), chat, peers, recent)),
        _ => {}
    }
    out.put("service_type", name.strip_prefix("messageAction").unwrap_or(name));
}

fn replied(id: i64, chat: i64, peers: &Peers, recent: &Recent) -> Value {
    recent.message(chat, id).unwrap_or_else(|| json!({ "message_id": id, "chat": peers.chat(chat), "date": 0 }))
}

fn add_reply(out: &mut Out, reply: &Value, chat: i64, peers: &Peers, place: Place, recent: &mut Recent) {
    if reply["_"] == "messageReplyStoryHeader" {
        out.put("reply_to_story", json!({ "chat": chat_id_of(&reply["peer"]).map(|id| peers.chat(id)), "id": reply["story_id"] }));
        return;
    }
    let to = reply["reply_to_msg_id"].as_i64();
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
        out.put("quote", quote.0);
    }
}

pub fn scheduled(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    describe::references(&message["media"]).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
    let mut nameless = message.clone();
    nameless["id"] = 0.into();
    let mut out = convert(&nameless, peers, &mut Recent::default())?;
    out["message_id"] = message["id"].clone();
    out["is_scheduled"] = true.into();
    Some(out)
}

pub fn convert(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    let chat = chat_id_of(&message["peer_id"])?;
    if message["_"] != "message" && message["_"] != "messageService" {
        return None;
    }
    let place = Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() };
    let mut out = Out(Map::new());
    let mine = message["out"] == true;
    out.copy("message_id", message, "id");
    let sender = chat_id_of(&message["from_id"]).unwrap_or(if mine && message["post"] != true { peers.me } else { chat });
    if sender > 0 {
        out.put("from", peers.user(sender));
    } else {
        out.put("sender_chat", peers.chat(sender));
    }
    out.put("chat", peers.chat(chat));
    out.copy("date", message, "date");
    if mine {
        out.put("outgoing", true);
    }
    if message["mentioned"] == true {
        out.put("is_mentioned", true);
    }
    if let Some(reply) = message.get("reply_to") {
        add_reply(&mut out, reply, chat, peers, place, recent);
    }
    if message["_"] == "messageService" {
        add_action(&mut out, message, chat, Some(sender).filter(|id| *id > 0), peers, recent);
    } else {
        if let Some(from) = message.get("fwd_from") {
            out.put("forward_origin", origin(from, peers));
            if message["post"] != true && from["saved_from_peer"].is_object() && from["channel_post"].is_i64() && sender < 0 {
                out.put("is_automatic_forward", true);
            }
        }
        if let Some(bot) = message["via_bot_id"].as_i64() {
            out.put("via_bot", peers.user(bot));
        }
        if message["edit_hide"] != true {
            out.copy("edit_date", message, "edit_date");
        }
        if message["noforwards"] == true {
            out.put("has_protected_content", true);
        }
        if let Some(group) = message["grouped_id"].as_i64() {
            out.put("media_group_id", group.to_string());
        }
        out.copy("author_signature", message, "post_author");
        out.copy("sender_boost_count", message, "from_boosts_applied");
        out.copy("paid_star_count", message, "paid_message_stars");
        out.copy("views", message, "views");
        out.copy("forwards", message, "forwards");
        if let Some(effect) = message["effect"].as_i64() {
            out.put("effect_id", effect.to_string());
        }
        let with_media = add_media(&mut out, &message["media"], place, peers, recent);
        add_preview(&mut out, message);
        if with_media && message["invert_media"] == true {
            out.put("show_caption_above_media", true);
        }
        let (text, entities) = if with_media { ("caption", "caption_entities") } else { ("text", "entities") };
        out.copy(text, message, "message");
        if message["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out.put(entities, from_telegram(&message["entities"], peers));
        }
    }
    describe::buttons(&message["reply_markup"]).into_iter().for_each(|(name, value)| out.put(name, value));
    if message["reactions"]["results"].as_array().is_some_and(|r| !r.is_empty()) {
        out.put("reactions", describe::reactions(&message["reactions"]));
    }
    let out = Value::Object(out.0);
    recent.put(chat, &out);
    Some(out)
}
