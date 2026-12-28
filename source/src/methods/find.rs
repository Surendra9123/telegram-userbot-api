// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::{formatted, plainly};
use super::text::{self, from_telegram};
use super::{one_message, person, target, target_of, Params};
use crate::accounts::peers::{channel_id, chat_id_of, CHANNEL_BASE};
use crate::accounts::{Account, ApiError};
use crate::schema::encode::{Book, Side};
use serde_json::{json, Value};
use std::rc::Rc;

const MOST_USERS: usize = 200;
const MOST: i64 = 100;
const LINKS: [&str; 3] = ["t.me/", "telegram.me/", "telegram.dog/"];
const ABOUT: [(&str, &str); 9] = [
    ("is_contact", "contact"),
    ("is_mutual_contact", "mutual_contact"),
    ("is_close_friend", "close_friend"),
    ("is_deleted", "deleted"),
    ("is_verified", "verified"),
    ("is_restricted", "restricted"),
    ("is_scam", "scam"),
    ("is_fake", "fake"),
    ("is_support", "support"),
];

pub async fn peer(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = match params.text("phone_number").filter(|_| params.get("chat_id").is_none()) {
        Some(phone) => {
            let phone: String = phone.chars().filter(char::is_ascii_digit).collect();
            let found = me.call("contacts.resolvePhone", &json!({ "phone": phone })).await.map_err(|e| match e.text.ends_with("PHONE_NOT_OCCUPIED") {
                true => ApiError::bad("this phone number has no Telegram account, or it cannot be found by number"),
                false => e,
            })?;
            chat_id_of(&found["peer"]).ok_or_else(|| ApiError::bad("chat not found"))?
        }
        None => target(me, params, "chat_id").await?,
    };
    if id < 0 && channel_id(id).is_none() && !me.peers.borrow().knows(id) {
        me.call("messages.getChats", &json!({ "id": [-id] })).await.map_err(|e| plainly(e, ""))?;
        if !me.peers.borrow().knows(id) {
            return Err(ApiError::bad("chat not found"));
        }
    }
    let peers = me.peers.borrow();
    let input = peers.find(&id.into(), Side::Peer).map_err(|_| ApiError::bad("chat not found"))?;
    let mut out = json!({ "chat": peers.chat(id), "input_peer": input });
    if let Some(hash) = peers.hash(id) {
        out["access_hash"] = hash.to_string().into();
    }
    Ok(out)
}

pub fn user(me: &Account, item: &Value) -> Value {
    let mut out = me.peers.borrow().user(item["id"].as_i64().unwrap_or(0));
    for (name, there) in ABOUT {
        if item[there] == true {
            out[name] = true.into();
        }
    }
    if item["phone"].as_str().is_some_and(|p| !p.is_empty()) {
        out["phone_number"] = item["phone"].clone();
    }
    let status = &item["status"];
    out["status"] = match status["_"].as_str().unwrap_or("") {
        _ if item["bot"] == true => return out,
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
    out
}

pub async fn users(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = match params.whole("user_ids")? {
        Some(Value::Array(all)) => all,
        Some(one) => vec![one],
        None => vec![person(me, params, "user_id").await?.into()],
    };
    if given.is_empty() || given.len() > MOST_USERS {
        return Err(ApiError::bad(format!("1 to {MOST_USERS} users are needed")));
    }
    let mut ids = Vec::new();
    for who in given {
        match target_of(me, &who).await {
            Ok(id) if id > 0 => ids.push(id),
            Err(e) if e.code != 400 => return Err(e),
            _ => {}
        }
    }
    if ids.is_empty() {
        return Ok(json!([]));
    }
    let found = me.call("users.getUsers", &json!({ "id": ids })).await.map_err(|e| plainly(e, ""))?;
    Ok(found.as_array().into_iter().flatten().filter(|u| u["_"] == "user").map(|u| user(me, u)).collect())
}

fn parts_of(link: &str) -> Option<(Value, i64, Option<i64>)> {
    let (path, query) = link.trim().split_once('?').unwrap_or((link.trim(), ""));
    let asked = |name: &str| query.split('&').find_map(|part| part.strip_prefix(name)?.strip_prefix('='));
    let number = |text: &str| text.parse::<i64>().ok().filter(|n| *n > 0);
    let channel = |text: &str| number(text).map(|n| Value::from(-CHANNEL_BASE - n));
    let comment = asked("comment").and_then(number);
    if let Some(kind) = path.strip_prefix("tg://") {
        let chat = match kind.trim_matches('/') {
            "resolve" => asked("domain")?.into(),
            "privatepost" => channel(asked("channel")?)?,
            _ => return None,
        };
        return Some((chat, number(asked("post")?)?, comment));
    }
    let path = path.strip_prefix("https://").or_else(|| path.strip_prefix("http://")).unwrap_or(path);
    let path = LINKS.iter().find_map(|start| path.strip_prefix(start))?;
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let (chat, rest) = match parts[..] {
        ["c", id, ref rest @ ..] => (channel(id)?, rest),
        ["s", name, ref rest @ ..] | [name, ref rest @ ..] => (name.into(), rest),
        _ => return None,
    };
    match rest {
        [id] | [_, id] => Some((chat, number(id)?, comment)),
        _ => None,
    }
}

async fn discussed(me: &Rc<Account>, chat: i64, id: i64) -> Result<Value, ApiError> {
    let mut found = me.call("messages.getDiscussionMessage", &json!({ "peer": chat, "msg_id": id })).await.map_err(|e| plainly(e, ""))?;
    match found["messages"].as_array_mut().and_then(Vec::pop) {
        Some(message) => Ok(message),
        None => Err(ApiError::bad("this message has no comments")),
    }
}

pub async fn by_link(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let link = params.text("link").ok_or_else(|| ApiError::bad("link is empty"))?;
    let (chat, id, comment) = parts_of(&link).ok_or_else(|| ApiError::bad("this is not a link to a message"))?;
    let mut place = (target_of(me, &chat).await?, id);
    if let Some(comment) = comment {
        let there = discussed(me, place.0, place.1).await?;
        place = (chat_id_of(&there["peer_id"]).unwrap_or(place.0), comment);
    }
    one_message(me, place.0, place.1).await?.ok_or_else(|| ApiError::bad("message not found"))
}

pub async fn link(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if chat > -CHANNEL_BASE {
        return Err(ApiError::bad("only messages in channels and supergroups have a link"));
    }
    let ask = json!({ "channel": chat, "id": params.message_id()?, "thread": params.flag("in_thread") });
    let mut answer = me.call("channels.exportMessageLink", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(answer["link"].take())
}

pub async fn discussion(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let found = discussed(me, chat, params.message_id()?).await?;
    me.message(&found).ok_or_else(|| ApiError::bad("message not found"))
}

fn who(me: &Account, peer: &Value) -> (&'static str, Value) {
    let (id, peers) = (chat_id_of(peer).unwrap_or(0), me.peers.borrow());
    if id > 0 { ("user", peers.user(id)) } else { ("chat", peers.chat(id)) }
}

pub async fn reactions(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut ask = json!({ "peer": chat, "id": params.message_id()?, "limit": params.int("limit").unwrap_or(MOST).clamp(1, MOST) });
    if let Some(offset) = params.text("offset") {
        ask["offset"] = offset.into();
    }
    let answer = me.call("messages.getMessageReactionsList", &ask).await.map_err(|e| plainly(e, ""))?;
    let one = |r: &Value| {
        let mut out = json!({ "type": super::describe::reaction(&r["reaction"]), "date": r["date"] });
        let (name, value) = who(me, &r["peer_id"]);
        out[name] = value;
        if r["big"] == true {
            out["is_big"] = true.into();
        }
        out
    };
    let mut out = json!({ "total_count": answer["count"], "reactions": answer["reactions"].as_array().into_iter().flatten().map(one).collect::<Vec<_>>() });
    if answer["next_offset"].is_string() {
        out["next_offset"] = answer["next_offset"].clone();
    }
    Ok(out)
}

pub async fn viewers(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = me.call("messages.getMessageReadParticipants", &json!({ "peer": chat, "msg_id": params.message_id()? })).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    Ok(answer.as_array().into_iter().flatten().map(|v| json!({ "user": peers.user(v["user_id"].as_i64().unwrap_or(0)), "date": v["date"] })).collect())
}

pub async fn translate(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "to_lang": params.text("to_language_code").ok_or_else(|| ApiError::bad("to_language_code is empty"))? });
    let many = params.get("message_ids").is_some();
    if let Some(words) = params.whole_text("text") {
        let entities = params.whole("entities")?.unwrap_or(Value::Null);
        let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
        ask["text"] = json!([{ "_": "textWithEntities", "text": words, "entities": text::to_telegram(&spans, &me.peers.borrow()) }]);
    } else {
        ask["peer"] = target(me, params, "chat_id").await?.into();
        ask["id"] = if many { params.ids("message_ids")? } else { vec![params.message_id()?] }.into();
    }
    let answer = me.call("messages.translateText", &ask).await.map_err(|e| plainly(e, "translate"))?;
    let peers = me.peers.borrow();
    let one = |t: &Value| {
        let mut out = json!({ "text": t["text"] });
        if t["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out["entities"] = from_telegram(&t["entities"], &peers);
        }
        out
    };
    let mut all: Vec<Value> = answer["result"].as_array().into_iter().flatten().map(one).collect();
    if many { Ok(all.into()) } else { all.pop().ok_or_else(|| ApiError::bad("there is no text to translate")) }
}

pub async fn send_as(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = me.call("channels.getSendAs", &json!({ "peer": chat })).await.map_err(|e| match e.text.ends_with("PEER_ID_INVALID") || e.text.ends_with("CHAT_ID_INVALID") {
        true => ApiError::bad("there is no choice of senders in this chat"),
        false => plainly(e, ""),
    })?;
    let one = |p: &Value| {
        let (name, value) = who(me, &p["peer"]);
        let mut out = json!({ "needs_premium": p["premium_required"] == true });
        out[name] = value;
        out
    };
    Ok(answer["peers"].as_array().into_iter().flatten().map(one).collect())
}

fn is_username(name: &str) -> bool {
    let fits = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && name.starts_with(|c: char| c.is_ascii_alphabetic());
    fits && (5..=32).contains(&name.len()) && !name.ends_with('_') && !name.contains("__")
}

pub async fn is_free(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("username").ok_or_else(|| ApiError::bad("username is empty"))?;
    let name = name.trim_start_matches('@');
    if !is_username(name) {
        return Err(ApiError::bad("a username has 5 to 32 letters, digits and single underscores, begins with a letter and does not end with an underscore"));
    }
    let mut ask = json!({ "username": name });
    let method = if params.get("chat_id").is_some() {
        ask["channel"] = target(me, params, "chat_id").await?.into();
        "channels.checkUsername"
    } else {
        "account.checkUsername"
    };
    match me.call(method, &ask).await {
        Err(e) if ["USERNAME_PURCHASE_AVAILABLE", "USERNAME_OCCUPIED", "USERNAME_INVALID"].iter().any(|n| e.text.ends_with(n)) => Ok(false.into()),
        other => other,
    }
}

pub async fn scheduled(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = match params.get("message_ids").or(params.get("message_id")) {
        Some(_) => me.call("messages.getScheduledMessages", &json!({ "peer": chat, "id": scheduled_ids(params)? })).await,
        None => me.call("messages.getScheduledHistory", &json!({ "peer": chat })).await,
    };
    let answer = answer.map_err(|e| plainly(e, ""))?;
    Ok(answer["messages"].as_array().into_iter().flatten().filter_map(|m| me.scheduled(m)).collect())
}

fn scheduled_ids(params: &Params) -> Result<Vec<i64>, ApiError> {
    let ids = if params.get("message_ids").is_some() { params.ids("message_ids")? } else { vec![params.message_id()?] };
    if ids.is_empty() || ids.len() > MOST as usize { Err(ApiError::bad(format!("1 to {MOST} message identifiers are needed"))) } else { Ok(ids) }
}

pub async fn send_scheduled(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "id": scheduled_ids(params)? });
    let answer = me.call("messages.sendScheduledMessages", &ask).await.map_err(|e| plainly(e, "send"))?;
    let new = answer["updates"].as_array().into_iter().flatten().filter(|u| u["_"] == "updateNewMessage" || u["_"] == "updateNewChannelMessage");
    Ok(new.filter_map(|u| me.message(&u["message"])).collect())
}

pub async fn delete_scheduled(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "id": scheduled_ids(params)? });
    me.call("messages.deleteScheduledMessages", &ask).await.map_err(|e| plainly(e, "delete"))?;
    Ok(true.into())
}
