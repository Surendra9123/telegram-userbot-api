// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::methods::chats::members::denied;
use crate::schema::encode::{number, Book, Side, Trouble};
use crate::utils;
use serde_json::{json, Map, Value};
use std::cell::Cell;
use std::collections::HashMap;

pub const CHANNEL_BASE: i64 = 1_000_000_000_000;
const SEEN: usize = 10_000;
const DAY: u32 = 24 * 60;
const DENIED: &str = "denied_permissions";
pub const DATES_AT_ONCE: usize = 2000;

pub type News = Vec<(i64, Option<String>)>;

struct Peer {
    hash: Option<i64>,
    data: Box<str>,
    used: Cell<u32>,
    noted: Cell<u32>,
}

impl Peer {
    fn new(hash: Option<i64>, data: &Value) -> Self {
        let now = minute();
        Peer { hash, data: data.to_string().into(), used: Cell::new(now), noted: Cell::new(now) }
    }

    fn data(&self) -> Value {
        serde_json::from_str(&self.data).unwrap_or(Value::Null)
    }

    fn touch(&self) {
        self.used.set(self.used.get().max(minute()));
    }

    fn stored(&self) -> String {
        self.noted.set(self.used.get());
        let mut out = format!("{{\"seen\":{}", self.used.get());
        if let Some(hash) = self.hash {
            out.push_str(&format!(",\"hash\":{hash}"));
        }
        let rest = self.data.trim_start_matches('{');
        if rest != "}" {
            out.push(',');
        }
        out + rest
    }
}

fn minute() -> u32 {
    #[cfg(feature = "fake")]
    let later = std::env::var("DAYS_LATER").ok().and_then(|d| d.parse::<f64>().ok()).unwrap_or(0.0) * DAY as f64;
    #[cfg(not(feature = "fake"))]
    let later = 0.0;
    (utils::wall() / 60.0 + later) as u32
}

#[derive(Default)]
pub struct Peers {
    pub me: i64,
    is_bot: bool,
    pub most: usize,
    people: usize,
    all: HashMap<i64, Peer>,
    seen: HashMap<i64, (i64, i64)>,
    names: HashMap<String, i64>,
}

pub fn chat_id_of(peer: &Value) -> Option<i64> {
    match peer["_"].as_str()? {
        "peerUser" => peer["user_id"].as_i64(),
        "peerChat" => peer["chat_id"].as_i64().map(|n| -n),
        "peerChannel" => peer["channel_id"].as_i64().map(|n| -CHANNEL_BASE - n),
        _ => None,
    }
}

pub fn channel_id(chat_id: i64) -> Option<i64> {
    (chat_id < -CHANNEL_BASE).then(|| -chat_id - CHANNEL_BASE)
}

pub fn named_in(message: &Value) -> impl Iterator<Item = i64> + '_ {
    let (from, reply) = (&message["fwd_from"], &message["reply_to"]);
    let peers = [&message["from_id"], &from["from_id"], &from["saved_from_peer"], &from["saved_from_id"], &reply["reply_to_peer_id"], &reply["reply_from"]["from_id"]];
    let entities = message["entities"].as_array().into_iter().flatten();
    let users = [&message["via_bot_id"], &message["media"]["user_id"]].into_iter().chain(entities.map(|e| &e["user_id"]));
    peers.into_iter().filter_map(chat_id_of).chain(users.filter_map(|u| u.as_i64().filter(|id| *id > 0)))
}

fn username_of(item: &Value) -> Option<&str> {
    let more = item["usernames"].as_array().and_then(|l| l.iter().find(|u| u["active"] == true)).and_then(|u| u["username"].as_str());
    item["username"].as_str().or(more)
}

fn clean_name(text: &str) -> &str {
    let text = text.trim();
    let text = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://")).unwrap_or(text);
    text.strip_prefix("t.me/").or_else(|| text.strip_prefix("telegram.me/")).unwrap_or(text).trim_start_matches('@').trim_end_matches('/')
}

impl Peers {
    pub fn load(me: i64, is_bot: bool, saved: Vec<(i64, String)>) -> Self {
        let mut out = Peers { me, is_bot, most: usize::MAX, ..Peers::default() };
        for (id, text) in saved {
            let mut data: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            let mut take = |name: &str| data.as_object_mut().and_then(|d| d.remove(name)).and_then(|h| h.as_i64());
            let (hash, seen) = (take("hash"), take("seen").and_then(|s| u32::try_from(s).ok()));
            let peer = Peer::new(hash, &data);
            seen.inspect(|s| peer.used.set(*s));
            peer.noted.set(seen.unwrap_or(0));
            out.put(id, peer, &data);
        }
        out
    }

    fn put(&mut self, id: i64, peer: Peer, data: &Value) {
        match self.all.insert(id, peer) {
            Some(old) => self.unname(id, &old),
            None => self.people += (id > 0) as usize,
        }
        if let Some(name) = data["username"].as_str() {
            self.names.insert(name.to_lowercase(), id);
        }
    }

    fn unname(&mut self, id: i64, old: &Peer) {
        if let Some(name) = old.data()["username"].as_str().map(str::to_lowercase) {
            if self.names.get(&name) == Some(&id) {
                self.names.remove(&name);
            }
        }
    }

    pub fn forget_old(&mut self) -> News {
        if self.people <= self.most {
            return Vec::new();
        }
        let mut people: Vec<(u32, i64)> = self.all.iter().filter(|(id, _)| **id > 0 && **id != self.me).map(|(id, p)| (p.used.get(), *id)).collect();
        people.sort_unstable();
        people.truncate(self.people - self.most + self.most / 10);
        people.iter().for_each(|(_, id)| self.forget(*id));
        people.into_iter().map(|p| (p.1, None)).collect()
    }

    fn forget(&mut self, id: i64) {
        if let Some(old) = self.all.remove(&id) {
            self.people -= (id > 0) as usize;
            self.unname(id, &old);
        }
    }

    pub fn dates(&mut self, days: u64) -> News {
        let (now, most) = (minute(), days.saturating_mul(DAY as u64));
        let too_old = |p: &Peer| most > 0 && now.saturating_sub(p.used.get()) as u64 > most;
        let gone: Vec<i64> = self.all.iter().filter(|(id, p)| **id != self.me && too_old(p)).map(|(id, _)| *id).collect();
        gone.iter().for_each(|id| self.forget(*id));
        let due = self.all.iter().filter(|(_, p)| p.used.get().saturating_sub(p.noted.get()) >= DAY).take(DATES_AT_ONCE);
        let mut out: News = due.map(|(id, p)| (*id, Some(p.stored()))).collect();
        out.extend(gone.into_iter().map(|id| (id, None)));
        out
    }

    pub fn knows(&self, id: i64) -> bool {
        self.all.contains_key(&id)
    }

    pub fn count(&self) -> (usize, usize) {
        (self.people, self.all.len() - self.people)
    }

    pub fn is_open(&self, chat: i64) -> bool {
        chat == self.me || self.is_bot || self.hash(chat).is_some() || chat < 0 && channel_id(chat).is_none()
    }

    pub fn saw(&mut self, message: &Value) {
        let (Some(chat), Some(id)) = (chat_id_of(&message["peer_id"]).filter(|c| self.is_open(*c)), message["id"].as_i64()) else { return };
        if let Some(peer) = self.all.get(&chat) {
            peer.touch();
        }
        for who in named_in(message) {
            if let Some(peer) = self.all.get(&who) {
                peer.touch();
            }
            if !self.is_open(who) && self.all.contains_key(&who) {
                if self.seen.len() >= SEEN {
                    self.seen.clear();
                }
                self.seen.insert(who, (chat, id));
            }
        }
    }

    pub fn knows_all_in(&self, message: &Value) -> bool {
        let chat = chat_id_of(&message["peer_id"]);
        chat.into_iter().chain(named_in(message)).all(|id| id == self.me || self.all.contains_key(&id))
    }

    fn through_message(&self, id: i64, side: Side) -> Option<Value> {
        let (chat, message) = self.seen.get(&id).copied().filter(|(chat, _)| self.is_open(*chat))?;
        let (name, field, number) = match (side, channel_id(id)) {
            (Side::User, None) => ("inputUserFromMessage", "user_id", id),
            (Side::Peer, None) => ("inputPeerUserFromMessage", "user_id", id),
            (Side::Channel, Some(channel)) => ("inputChannelFromMessage", "channel_id", channel),
            (Side::Peer, Some(channel)) => ("inputPeerChannelFromMessage", "channel_id", channel),
            _ => return None,
        };
        let mut out = json!({ "_": name, "peer": self.find(&chat.into(), Side::Peer).ok()?, "msg_id": message });
        out[field] = number.into();
        Some(out)
    }

    pub fn hash(&self, id: i64) -> Option<i64> {
        self.all.get(&id).and_then(|p| {
            p.touch();
            p.hash
        })
    }

    pub fn learn(&mut self, items: &Value) -> News {
        let mut news = Vec::new();
        for item in items.as_array().into_iter().flatten() {
            let Some((id, mut hash, data)) = describe(item) else { continue };
            let old = self.all.get(&id);
            if let Some(old) = old {
                old.touch();
            }
            if item["min"] == true {
                if old.is_some_and(|p| p.hash.is_some()) {
                    continue;
                }
                hash = None;
            } else if hash.is_none() {
                hash = old.and_then(|p| p.hash);
            }
            let peer = Peer::new(hash, &data);
            if old.is_some_and(|p| p.hash == hash && p.data == peer.data) {
                continue;
            }
            news.push((id, Some(peer.stored())));
            self.put(id, peer, &data);
        }
        news
    }

    pub fn learn_rights(&mut self, update: &Value) -> News {
        let Some((id, old)) = chat_id_of(&update["peer"]).and_then(|id| Some((id, self.all.get(&id)?))) else { return Vec::new() };
        let mut data = old.data();
        let rights = denied(&update["default_banned_rights"]);
        if data["type"] == "channel" || data[DENIED] == rights {
            return Vec::new();
        }
        data[DENIED] = rights;
        let peer = Peer::new(old.hash, &data);
        let news = vec![(id, Some(peer.stored()))];
        self.put(id, peer, &data);
        news
    }

    pub fn user(&self, id: i64) -> Value {
        let mut out = Map::new();
        out.insert("id".into(), id.into());
        let data = self.all.get(&id).map_or(Value::Null, Peer::data);
        out.insert("is_bot".into(), (data["bot"] == true).into());
        out.insert("first_name".into(), data["first_name"].as_str().unwrap_or("").into());
        for name in OF_USERS {
            if let Some(value) = data.get(name) {
                out.insert(name.into(), value.clone());
            }
        }
        Value::Object(out)
    }

    pub fn chat(&self, id: i64) -> Value {
        let mut out = Map::new();
        out.insert("id".into(), id.into());
        let data = self.all.get(&id).map_or(Value::Null, Peer::data);
        for name in ["title", "first_name", "last_name", "username"] {
            if let Some(value) = data.get(name) {
                out.insert(name.into(), value.clone());
            }
        }
        let usual = if id > 0 { "private" } else if channel_id(id).is_some() { "supergroup" } else { "group" };
        out.insert("type".into(), data["type"].as_str().unwrap_or(usual).into());
        if data["bot"] == true {
            out.insert("is_bot".into(), true.into());
        }
        for name in OF_CHATS {
            if data[name] == true {
                out.insert(name.into(), true.into());
            }
        }
        if let Some(rights) = data.get(DENIED) {
            out.insert(DENIED.into(), rights.clone());
        }
        Value::Object(out)
    }

    pub fn id_of(&self, who: &Value) -> Result<i64, Trouble> {
        if let Some(id) = chat_id_of(who).or_else(|| number(who)) {
            return Ok(id);
        }
        let Some(text) = who.as_str() else { return Err(Trouble::Wrong("a chat must be a number or a @username".into())) };
        if ["me", "self"].contains(&text) {
            return Ok(self.me);
        }
        let name = clean_name(text);
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(Trouble::Wrong("chat not found".into()));
        }
        self.names.get(&name.to_lowercase()).copied().ok_or_else(|| Trouble::Unknown(name.to_string()))
    }
}

pub fn id_in(item: &Value) -> Option<i64> {
    describe(item).map(|(id, ..)| id)
}

const MARKS: [(&str, &str); 20] = [
    ("is_deleted", "deleted"),
    ("is_verified", "verified"),
    ("is_restricted", "restricted"),
    ("is_scam", "scam"),
    ("is_fake", "fake"),
    ("is_contact", "contact"),
    ("is_mutual_contact", "mutual_contact"),
    ("is_close_friend", "close_friend"),
    ("is_support", "support"),
    ("is_stories_hidden", "stories_hidden"),
    ("is_creator", "creator"),
    ("is_call_active", "call_active"),
    ("is_call_not_empty", "call_not_empty"),
    ("has_protected_content", "noforwards"),
    ("sign_messages", "signatures"),
    ("show_message_sender_name", "signature_profiles"),
    ("has_automatic_translation", "autotranslation"),
    ("has_forum_tabs", "forum_tabs"),
    ("has_forum_sidebar", "forum_sidebar"),
    ("has_direct_messages_group", "broadcast_messages_allowed"),
];
const OF_USERS: [&str; 14] =
    ["last_name", "username", "language_code", "is_premium", "is_deleted", "is_verified", "is_restricted", "is_scam", "is_fake", "is_contact", "is_mutual_contact", "is_close_friend", "is_support", "is_stories_hidden"];
const OF_CHATS: [&str; 19] = [
    "is_forum",
    "is_direct_messages",
    "is_verified",
    "is_restricted",
    "is_scam",
    "is_fake",
    "is_support",
    "is_stories_hidden",
    "is_creator",
    "is_admin",
    "is_call_active",
    "is_call_not_empty",
    "has_protected_content",
    "sign_messages",
    "show_message_sender_name",
    "has_automatic_translation",
    "has_forum_tabs",
    "has_forum_sidebar",
    "has_direct_messages_group",
];

fn describe(item: &Value) -> Option<(i64, Option<i64>, Value)> {
    let id = item["id"].as_i64()?;
    let mut data = Map::new();
    let mut take = |name: &str, value: Option<Value>| {
        if let Some(value) = value.filter(|v| !v.is_null()) {
            data.insert(name.into(), value);
        }
    };
    let text = |name: &str| item.get(name).filter(|v| v.as_str().is_some_and(|s| !s.is_empty())).cloned();
    let yes = |name: &str| (item[name] == true).then_some(Value::Bool(true));
    let rights = || item.get("default_banned_rights").filter(|r| r.is_object()).map(denied);
    let full = match item["_"].as_str()? {
        "user" => {
            take("type", Some("private".into()));
            let name = if item["deleted"] == true { Some("Deleted Account".into()) } else { text("first_name").or(Some("".into())) };
            take("first_name", name);
            take("last_name", text("last_name"));
            take("bot", yes("bot"));
            take("language_code", text("lang_code"));
            take("is_premium", yes("premium"));
            id
        }
        "chat" | "chatForbidden" => {
            take("type", Some("group".into()));
            take("title", text("title"));
            take(DENIED, rights());
            -id
        }
        "channel" | "channelForbidden" => {
            take("type", Some(if item["broadcast"] == true { "channel" } else { "supergroup" }.into()));
            take("title", text("title"));
            take("is_forum", yes("forum"));
            take("is_direct_messages", yes("monoforum"));
            take(DENIED, rights().filter(|_| item["broadcast"] != true));
            -CHANNEL_BASE - id
        }
        "community" | "communityForbidden" => {
            take("type", Some("community".into()));
            take("title", text("title"));
            -CHANNEL_BASE - id
        }
        _ => return None,
    };
    take("username", username_of(item).map(Value::from));
    take("is_admin", item["admin_rights"].is_object().then_some(true.into()));
    for (name, there) in MARKS {
        take(name, yes(there));
    }
    Some((full, item["access_hash"].as_i64(), Value::Object(data)))
}

impl Book for Peers {
    fn find(&self, who: &Value, side: Side) -> Result<Value, Trouble> {
        let id = self.id_of(who)?;
        if id == self.me && side != Side::Channel {
            return Ok(json!({ "_": if side == Side::User { "inputUserSelf" } else { "inputPeerSelf" } }));
        }
        if let Some(found) = Some(id).filter(|id| !self.is_open(*id)).and_then(|id| self.through_message(id, side)) {
            return Ok(found);
        }
        let unknown = || Trouble::Unknown(id.to_string());
        let hash = || self.hash(id).ok_or_else(unknown);
        let of_user = || self.hash(id).or(self.is_bot.then_some(0)).ok_or_else(unknown);
        match (side, channel_id(id)) {
            (Side::Peer, Some(channel)) => Ok(json!({ "_": "inputPeerChannel", "channel_id": channel, "access_hash": hash()? })),
            (Side::Channel, Some(channel)) => Ok(json!({ "_": "inputChannel", "channel_id": channel, "access_hash": hash()? })),
            (Side::Peer, None) if id < 0 => Ok(json!({ "_": "inputPeerChat", "chat_id": -id })),
            (Side::Peer, None) if id > 0 => Ok(json!({ "_": "inputPeerUser", "user_id": id, "access_hash": of_user()? })),
            (Side::User, None) if id > 0 => Ok(json!({ "_": "inputUser", "user_id": id, "access_hash": of_user()? })),
            (Side::User, _) => Err(Trouble::Wrong("a user is needed here".into())),
            (Side::Channel, _) => Err(Trouble::Wrong("a channel or supergroup is needed here".into())),
            _ => Err(Trouble::Wrong("chat_id is empty".into())),
        }
    }
}
