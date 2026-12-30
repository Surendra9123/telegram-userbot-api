// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{channel_id, chat_id_of, id_in};
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{PAGE, USERS_AT_ONCE};
use crate::constants::names::{CHAT_KINDS_WANTED, TOP_CATEGORIES};
use crate::methods::account::privacy::one_of;
use crate::methods::chats::info;
use crate::methods::errors::plainly;
use crate::methods::params::{person, target, target_of, Params};
use crate::schema::encode::{Book, Side};
use crate::shapes;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn peer(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = match params.text("phone_number").filter(|_| params.get("chat_id").is_none()) {
        Some(phone) => {
            let phone: String = phone.chars().filter(char::is_ascii_digit).collect();
            let found = me.call("contacts.resolvePhone", &json!({ "phone": phone })).await.map_err(|e| match e.text.ends_with("PHONE_NOT_OCCUPIED") {
                true => ApiError::bad("this phone number has no Telegram account, or it cannot be found by number."),
                false => e,
            })?;
            chat_id_of(&found["peer"]).ok_or_else(|| ApiError::bad("chat not found"))?
        }
        None if params.flag("local") => {
            let peers = me.peers.borrow();
            let id = params.get("chat_id").and_then(|who| peers.id_of(who).ok());
            let is_open = |id: &i64| peers.knows(*id) && (peers.hash(*id).is_some() || *id < 0 && channel_id(*id).is_none());
            id.filter(is_open).ok_or_else(|| ApiError::bad("chat not found"))?
        }
        None => target(me, params, "chat_id").await?,
    };
    let is_known = || {
        let peers = me.peers.borrow();
        id == me.id || if id < 0 && channel_id(id).is_none() { peers.knows(id) } else { !me.is_bot || peers.hash(id).is_some() }
    };
    if !is_known() {
        me.look_up(id).await?;
        if !is_known() {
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
    for (name, there) in CHAT_KINDS_WANTED {
        if item[there] == true {
            out[name] = true.into();
        }
    }
    if item["phone"].as_str().is_some_and(|p| !p.is_empty()) {
        out["phone_number"] = item["phone"].clone();
    }
    if item["bot"] != true {
        shapes::status(&mut out, &item["status"]);
    } else {
        out["can_join_groups"] = (item["bot_nochats"] != true).into();
        out["supports_inline_queries"] = item["bot_inline_placeholder"].is_string().into();
    }
    for (name, there) in [("active_users_count", "bot_active_users"), ("inline_query_placeholder", "bot_inline_placeholder"), ("paid_message_star_count", "send_paid_messages_stars")] {
        if !item[there].is_null() && item[there] != "" {
            out[name] = item[there].clone();
        }
    }
    info::looks(me, id_in(item).unwrap_or(0), item, &mut out);
    out
}

pub async fn users(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = match params.whole("user_ids")? {
        Some(Value::Array(all)) => all,
        Some(one) => vec![one],
        None => vec![person(me, params, "user_id").await?.into()],
    };
    if given.is_empty() || given.len() > USERS_AT_ONCE {
        return Err(ApiError::bad(format!("1 to {USERS_AT_ONCE} users are needed.")));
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

fn is_username(name: &str) -> bool {
    let fits = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && name.starts_with(|c: char| c.is_ascii_alphabetic());
    fits && (5..=32).contains(&name.len()) && !name.ends_with('_') && !name.contains("__")
}

pub async fn is_free(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("username").ok_or_else(|| ApiError::bad("username is empty"))?;
    let name = name.trim_start_matches('@');
    if !is_username(name) {
        return Err(ApiError::bad("a username has 5 to 32 letters, digits and single underscores, begins with a letter and does not end with an underscore."));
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

pub async fn common(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "user_id": person(me, params, "user_id").await?, "max_id": 0, "limit": params.limit(PAGE) });
    let answer = me.call("messages.getCommonChats", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    Ok(answer["chats"].as_array().into_iter().flatten().filter_map(id_in).map(|id| peers.chat(id)).collect())
}

pub async fn top_chats(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = one_of(&TOP_CATEGORIES, |c| c.0, Some(params.text("filter").unwrap_or_else(|| "users".into())), "filter")?;
    let mut ask = json!({ "offset": params.int("offset").unwrap_or(0).max(0), "limit": params.limit(PAGE), "hash": 0 });
    ask[wanted.1] = true.into();
    let answer = me.call("contacts.getTopPeers", &ask).await?;
    let name = format!("topPeerCategory{}", wanted.2);
    let found = answer["categories"].as_array().into_iter().flatten().find(|c| c["category"]["_"] == name).unwrap_or(&Value::Null);
    let peers = me.peers.borrow();
    Ok(found["peers"].as_array().into_iter().flatten().filter_map(|p| chat_id_of(&p["peer"])).map(|id| peers.chat(id)).collect())
}

pub async fn search(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = me.call("contacts.search", &json!({ "q": params.needed("query")?, "limit": params.limit(PAGE) })).await.map_err(|e| match e.text.ends_with("SEARCH_QUERY_EMPTY") || e.text.ends_with("QUERY_TOO_SHORT") {
        true => ApiError::bad("the query is too short."),
        false => e,
    })?;
    let peers = me.peers.borrow();
    let list = |name: &str| answer[name].as_array().into_iter().flatten().filter_map(chat_id_of).map(|id| peers.chat(id)).collect::<Vec<_>>();
    Ok(json!({ "my_chats": list("my_results"), "chats": list("results") }))
}

pub async fn similar(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = if params.get("chat_id").is_some() { json!({ "channel": target(me, params, "chat_id").await? }) } else { json!({}) };
    let answer = me.call("channels.getChannelRecommendations", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let one = |item: &Value| {
        let mut out = peers.chat(id_in(item)?);
        if item["participants_count"].is_i64() {
            out["member_count"] = item["participants_count"].clone();
        }
        Some(out)
    };
    let all: Vec<Value> = answer["chats"].as_array().into_iter().flatten().filter_map(one).collect();
    Ok(json!({ "total_count": answer["count"].as_i64().unwrap_or(all.len() as i64), "chats": all }))
}
