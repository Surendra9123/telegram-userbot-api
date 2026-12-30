// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::edit::place;
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::PAGE;
use crate::methods::agreed;
use crate::methods::errors::{plainly, unchanged};
use crate::methods::params::{person, target, Params};
use crate::schema::encode::number;
use crate::shapes;
use serde_json::{json, Value};
use std::rc::Rc;

pub fn wanted_reactions(params: &Params) -> Result<Vec<Value>, ApiError> {
    let given = match params.text("reaction") {
        Some(emoji) if !emoji.starts_with(['[', '{']) => json!([emoji]),
        _ => params.whole("reaction")?.unwrap_or_else(|| json!([])),
    };
    reactions_in(&if given.is_array() { given } else { json!([given]) })
}

pub fn reactions_in(given: &Value) -> Result<Vec<Value>, ApiError> {
    let one = |r: &Value| match r["type"].as_str().or(r.as_str().map(|_| "text")) {
        Some("text") => Ok(json!({ "_": "reactionEmoji", "emoticon": r })),
        Some("emoji") => Ok(json!({ "_": "reactionEmoji", "emoticon": r["emoji"] })),
        Some("custom_emoji") => Ok(json!({ "_": "reactionCustomEmoji", "document_id": number(&r["custom_emoji_id"]) })),
        Some("paid") => Ok(json!({ "_": "reactionPaid" })),
        _ => Err(ApiError::bad("type of a reaction must be emoji, custom_emoji or paid.")),
    };
    given.as_array().into_iter().flatten().map(one).collect()
}

pub async fn react(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let ask = json!({ "peer": chat, "msg_id": id, "big": params.flag("is_big"), "reaction": wanted_reactions(params)? });
    unchanged(me.call("messages.sendReaction", &ask).await).map_err(|e| plainly(e, "react"))?;
    Ok(true.into())
}

pub async fn remove_reactions(me: &Rc<Account>, params: &Params, all: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let name = if params.get("actor_chat_id").is_some() { "actor_chat_id" } else { "user_id" };
    let who = person(me, params, name).await?;
    if all {
        me.call("messages.deleteParticipantReactions", &json!({ "peer": chat, "participant": who })).await
    } else {
        me.call("messages.deleteParticipantReaction", &json!({ "peer": chat, "msg_id": params.message_id()?, "participant": who })).await
    }
    .map_err(|e| plainly(e, "delete reactions"))
    .map(agreed)
}

pub fn who(me: &Account, peer: &Value) -> (&'static str, Value) {
    let (id, peers) = (chat_id_of(peer).unwrap_or(0), me.peers.borrow());
    if id > 0 { ("user", peers.user(id)) } else { ("chat", peers.chat(id)) }
}

pub async fn reacted(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut ask = json!({ "peer": chat, "id": params.message_id()?, "limit": params.limit(PAGE) });
    if let Some(offset) = params.text("offset") {
        ask["offset"] = offset.into();
    }
    let answer = me.call("messages.getMessageReactionsList", &ask).await.map_err(|e| plainly(e, ""))?;
    let one = |r: &Value| {
        let mut out = json!({ "type": shapes::reaction(&r["reaction"]), "date": r["date"] });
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

pub async fn available(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("messages.getAvailableReactions", &json!({ "hash": 0 })).await?;
    let one = |r: &Value| json!({ "emoji": r["reaction"], "title": r["title"], "is_premium": r["premium"] == true });
    Ok(answer["reactions"].as_array().into_iter().flatten().filter(|r| r["inactive"] != true).map(one).collect())
}
