// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::Peers;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::PAGE;
use crate::methods::errors::plainly;
use crate::methods::params::{person, target, Params};
use crate::methods::set;
use serde_json::{json, Map, Value};
use std::rc::Rc;

pub fn shown(link: &Value, peers: &Peers) -> Value {
    let mut out = Map::new();
    let yes = |name: &str| Value::from(link[name] == true);
    out.insert("invite_link".into(), link["link"].clone());
    out.insert("creator".into(), peers.user(link["admin_id"].as_i64().unwrap_or(0)));
    out.insert("creates_join_request".into(), yes("request_needed"));
    out.insert("is_primary".into(), yes("permanent"));
    out.insert("is_revoked".into(), yes("revoked"));
    let more = [("name", "title"), ("expire_date", "expire_date"), ("member_limit", "usage_limit"), ("member_count", "usage"), ("pending_join_request_count", "requested")];
    for (name, there) in more {
        if !link[there].is_null() {
            out.insert(name.into(), link[there].clone());
        }
    }
    let price = &link["subscription_pricing"];
    if price.is_object() {
        out.insert("subscription_period".into(), price["period"].clone());
        out.insert("subscription_price".into(), price["amount"].clone());
    }
    Value::Object(out)
}

fn link_of(params: &Params) -> Result<String, ApiError> {
    params.text("invite_link").ok_or_else(|| ApiError::bad("invite_link is empty"))
}

pub fn hash_in(link: &str) -> Option<&str> {
    let rest = link.trim().trim_start_matches("https://").trim_start_matches("http://");
    let rest = rest.strip_prefix("t.me/").or_else(|| rest.strip_prefix("telegram.me/")).or_else(|| rest.strip_prefix("tg://join?invite="))?;
    let hash = match link.contains("tg://") {
        true => rest,
        false => rest.strip_prefix('+').or_else(|| rest.strip_prefix("joinchat/"))?,
    };
    hash.split(['?', '/', '#', '&']).next().filter(|h| !h.is_empty())
}

pub async fn export(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut answer = me.call("messages.exportChatInvite", &json!({ "peer": chat, "legacy_revoke_permanent": true })).await.map_err(|e| plainly(e, ""))?;
    Ok(answer["link"].take())
}

pub async fn create(me: &Rc<Account>, params: &Params, paid: bool) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "request_needed": params.flag("creates_join_request") });
    for (name, there) in [("expire_date", "expire_date"), ("member_limit", "usage_limit")] {
        if let Some(n) = params.int(name).filter(|n| *n > 0) {
            ask[there] = n.into();
        }
    }
    if let Some(name) = params.text("name") {
        ask["title"] = name.into();
    }
    if paid {
        let number = |name: &str| params.int(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")));
        ask["subscription_pricing"] = json!({ "_": "starsSubscriptionPricing", "period": number("subscription_period")?, "amount": number("subscription_price")? });
    }
    let answer = me.call("messages.exportChatInvite", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(shown(&answer, &me.peers.borrow()))
}

pub async fn edit(me: &Rc<Account>, params: &Params, paid: bool) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "link": link_of(params)? });
    let is_given = |name: &str| !params.flag("keep_unchanged") || params.all.get(name).is_some_and(|v| !v.is_null());
    if is_given("name") {
        ask["title"] = params.text("name").unwrap_or_default().into();
    }
    for (name, there) in [("expire_date", "expire_date"), ("member_limit", "usage_limit")] {
        if !paid && is_given(name) {
            ask[there] = params.int(name).unwrap_or(0).into();
        }
    }
    if !paid && is_given("creates_join_request") {
        ask["request_needed"] = params.flag("creates_join_request").into();
    }
    let answer = me.call("messages.editExportedChatInvite", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(shown(&answer["invite"], &me.peers.borrow()))
}

pub async fn revoke(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "link": link_of(params)?, "revoked": true });
    let answer = me.call("messages.editExportedChatInvite", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(shown(&answer["invite"], &me.peers.borrow()))
}

pub async fn list(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let admin = if params.get("user_id").is_some() { person(me, params, "user_id").await? } else { me.id };
    let mut ask = json!({ "peer": chat, "admin_id": admin, "revoked": params.flag("revoked"), "limit": params.limit(PAGE) });
    if let (Some(date), Some(link)) = (params.int("offset_date"), params.text("offset_link")) {
        ask["offset_date"] = date.into();
        ask["offset_link"] = link.into();
    }
    let answer = me.call("messages.getExportedChatInvites", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let links: Vec<Value> = answer["invites"].as_array().into_iter().flatten().map(|l| shown(l, &peers)).collect();
    Ok(json!({ "total_count": answer["count"], "invite_links": links }))
}

pub async fn people(me: &Rc<Account>, params: &Params, waiting: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if !waiting {
        link_of(params)?;
    }
    let mut ask = json!({ "peer": chat, "requested": waiting, "offset_date": 0, "offset_user": { "_": "inputUserEmpty" }, "limit": params.limit(PAGE) });
    if let Some(link) = params.text("invite_link") {
        ask["link"] = link.into();
    }
    if let Some(query) = params.text("query") {
        ask["q"] = query.into();
    }
    if let (Some(date), Some(user)) = (params.int("offset_date"), params.int("offset_user_id")) {
        ask["offset_date"] = date.into();
        ask["offset_user"] = user.into();
    }
    let answer = me.call("messages.getChatInviteImporters", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let one = |r: &Value| {
        let mut out = json!({ "user": peers.user(r["user_id"].as_i64().unwrap_or(0)), "date": r["date"] });
        if !r["about"].is_null() {
            out["bio"] = r["about"].clone();
        }
        if let Some(by) = r["approved_by"].as_i64() {
            out["approved_by"] = peers.user(by);
        }
        out
    };
    let all: Vec<Value> = answer["importers"].as_array().into_iter().flatten().map(one).collect();
    Ok(json!({ "total_count": answer["count"], if waiting { "requests" } else { "members" }: all }))
}

pub async fn decide_all(me: &Rc<Account>, params: &Params, approve: bool) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "approved": approve });
    if let Some(link) = params.text("invite_link") {
        ask["link"] = link.into();
    }
    set(me, "messages.hideAllChatJoinRequests", ask).await
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "messages.deleteExportedChatInvite", json!({ "peer": target(me, params, "chat_id").await?, "link": link_of(params)? })).await
}

pub async fn decide(me: &Rc<Account>, params: &Params, approve: bool) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "user_id": person(me, params, "user_id").await?, "approved": approve });
    me.call("messages.hideChatJoinRequest", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn look(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let link = link_of(params)?;
    let hash = hash_in(&link).ok_or_else(|| ApiError::bad("the invite link is wrong or has expired."))?;
    let answer = me.call("messages.checkChatInvite", &json!({ "hash": hash })).await.map_err(|e| plainly(e, ""))?;
    if answer["chat"].is_object() {
        me.learn(&json!([answer["chat"]]));
        let chat = crate::accounts::peers::id_in(&answer["chat"]).unwrap_or(0);
        return Ok(json!({ "is_member": answer["_"] == "chatInviteAlready", "chat": me.peers.borrow().chat(chat) }));
    }
    let kind = if answer["broadcast"] == true { "channel" } else if answer["channel"] == true { "supergroup" } else { "group" };
    let mut out = json!({ "is_member": false, "title": answer["title"], "type": kind, "member_count": answer["participants_count"], "creates_join_request": answer["request_needed"] == true });
    if answer["about"].is_string() {
        out["description"] = answer["about"].clone();
    }
    Ok(out)
}

pub async fn join(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = params.text("invite_link").or(params.whole_text("chat_id")).ok_or_else(|| ApiError::bad("chat_id or invite_link is needed."))?;
    let hash = hash_in(&given);
    let answer = match hash {
        Some(hash) => me.call("messages.importChatInvite", &json!({ "hash": hash })).await,
        None => {
            let who = Value::from(given.clone());
            me.find_chat(&who).await?;
            me.call("channels.joinChannel", &json!({ "channel": who })).await
        }
    };
    if let Some(checked) = answer.as_ref().ok().filter(|answer| answer["_"] == "messages.chatInviteJoinResultWebView") {
        let query = checked["query_id"].as_i64().unwrap_or(0);
        let view = me.call("messages.requestChatJoinWebView", &json!({ "query_id": query, "platform": "android" })).await.map_err(|e| plainly(e, ""))?;
        let bot = me.peers.borrow().user(checked["bot_id"].as_i64().unwrap_or(0));
        return Ok(json!({ "status": "bot_check", "bot": bot, "url": view["url"], "query_id": query.to_string() }));
    }
    let id = match (&answer, hash) {
        (Err(e), _) if e.text.ends_with("INVITE_REQUEST_SENT") => return Ok(json!({ "status": "requested" })),
        (Err(e), Some(hash)) if e.text.ends_with("USER_ALREADY_PARTICIPANT") => {
            let found = me.call("messages.checkChatInvite", &json!({ "hash": hash })).await?;
            me.learn(&json!([found["chat"]]));
            crate::accounts::peers::id_in(&found["chat"])
        }
        (Err(e), None) if e.text.ends_with("USER_ALREADY_PARTICIPANT") => me.peers.borrow().id_of(&given.into()).ok(),
        (Err(e), _) => return Err(plainly(e.clone(), "")),
        (Ok(answer), Some(_)) => answer["updates"]["chats"].as_array().and_then(|c| c.first()).and_then(crate::accounts::peers::id_in),
        (Ok(_), None) => me.peers.borrow().id_of(&given.into()).ok(),
    };
    let id = id.ok_or_else(|| ApiError::new(500, "Internal Server Error: Telegram did not name the chat."))?;
    Ok(json!({ "status": "joined", "chat": me.peers.borrow().chat(id) }))
}
