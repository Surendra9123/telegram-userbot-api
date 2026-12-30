// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::list::on;
use crate::accounts::peers::{channel_id, id_in};
use crate::accounts::{Account, ApiError};
use crate::methods::errors::{of_username, plainly, unchanged};
use crate::methods::messages::media;
use crate::methods::messages::reactions::{reactions_in, who};
use crate::methods::params::{people, target, target_of, Params};
use crate::methods::{agreed, set};
use crate::methods::table::told;
use serde_json::{json, Value};
use std::rc::Rc;

const LIMIT: f64 = 60.0;
const OPTIONS: [(&str, &str); 6] = [
    ("is_forum", "channels.toggleForum"),
    ("join_by_request", "channels.toggleJoinRequest"),
    ("join_to_send_messages", "channels.toggleJoinToSend"),
    ("has_visible_history", "channels.togglePreHistoryHidden"),
    ("has_hidden_members", "channels.toggleParticipantsHidden"),
    ("has_aggressive_anti_spam_enabled", "channels.toggleAntiSpam"),
];

pub async fn send_as_list(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = me.call("channels.getSendAs", &json!({ "peer": chat, "for_paid_reactions": params.flag("for_paid_reactions") })).await.map_err(|e| match e.text.ends_with("PEER_ID_INVALID") || e.text.ends_with("CHAT_ID_INVALID") {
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

pub async fn create(me: &Rc<Account>, params: &Params, kind: &str) -> Result<Value, ApiError> {
    let title = params.text("title").ok_or_else(|| ApiError::bad("title must be non-empty"))?;
    let (answer, left) = if kind == "group" {
        let mut answer = me.call("messages.createChat", &json!({ "users": people(me, params).await?, "title": title })).await.map_err(|e| plainly(e, ""))?;
        let left: Vec<Value> = answer["missing_invitees"].as_array().into_iter().flatten().map(|m| m["user_id"].clone()).collect();
        (answer["updates"].take(), left)
    } else {
        let mut ask = json!({ "title": title, "about": params.whole_text("description").unwrap_or_default(), "forum": params.flag("is_forum") });
        ask[if kind == "channel" { "broadcast" } else { "megagroup" }] = true.into();
        if params.flag("for_import") {
            ask["for_import"] = true.into();
        }
        if let Some(seconds) = params.int("message_auto_delete_time").filter(|n| *n > 0) {
            ask["ttl_period"] = seconds.into();
        }
        (me.call("channels.createChannel", &ask).await.map_err(|e| plainly(e, ""))?, Vec::new())
    };
    let id = answer["chats"].as_array().and_then(|c| c.first()).and_then(id_in);
    let id = id.ok_or_else(|| ApiError::new(500, "Internal Server Error: the chat was created, but Telegram did not name it"))?;
    let mut out = me.peers.borrow().chat(id);
    if !left.is_empty() {
        out["missing_user_ids"] = left.into();
    }
    Ok(out)
}

fn no_private(chat: i64, what: &str) -> Result<(), ApiError> {
    if chat > 0 { Err(ApiError::bad(format!("can't change private chat {what}"))) } else { Ok(()) }
}

pub async fn set_title(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "title")?;
    let title = params.text("title").ok_or_else(|| ApiError::bad("title must be non-empty"))?;
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.editTitle", &json!({ "channel": chat, "title": title })).await,
        None => me.call("messages.editChatTitle", &json!({ "chat_id": -chat, "title": title })).await,
    };
    let answer = unchanged(answer).map_err(|e| plainly(e, ""))?;
    Ok(told(me, params, &answer))
}

pub async fn set_description(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "description")?;
    me.call("messages.editChatAbout", &json!({ "peer": chat, "about": params.whole_text("description").unwrap_or_default() })).await.map_err(|e| plainly(e, "")).map(agreed)
}

pub async fn set_photo(me: &Rc<Account>, params: &Params, remove: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "photo")?;
    let photo = if remove { json!({ "_": "inputChatPhotoEmpty" }) } else { media::picture(me, params, "photo").await? };
    let answer = match channel_id(chat) {
        Some(_) => me.call_within("channels.editPhoto", &json!({ "channel": chat, "photo": photo }), LIMIT).await,
        None => me.call_within("messages.editChatPhoto", &json!({ "chat_id": -chat, "photo": photo }), LIMIT).await,
    };
    let answer = unchanged(answer).map_err(|e| plainly(e, ""))?;
    Ok(told(me, params, &answer))
}

pub async fn set_stickers(me: &Rc<Account>, params: &Params, remove: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if channel_id(chat).is_none() {
        return Err(ApiError::bad("method is available only in supergroups"));
    }
    let set = match remove {
        true => json!({ "_": "inputStickerSetEmpty" }),
        false => json!({ "_": "inputStickerSetShortName", "short_name": params.text("sticker_set_name").ok_or_else(|| ApiError::bad("sticker_set_name is empty"))? }),
    };
    unchanged(me.call("channels.setStickers", &json!({ "channel": chat, "stickerset": set })).await).map_err(|e| plainly(e, "")).map(agreed)
}

pub async fn slow_mode(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let seconds = params.int("slow_mode_delay").ok_or_else(|| ApiError::bad("slow_mode_delay is empty"))?;
    let chat = target(me, params, "chat_id").await?;
    set(me, "channels.toggleSlowMode", json!({ "channel": chat, "seconds": seconds })).await.map_err(|e| match e.text.ends_with("SECONDS_INVALID") {
        true => ApiError::bad("slow_mode_delay must be 0, 5, 10, 30, 60, 300, 900 or 3600"),
        false => e,
    })
}

pub async fn username(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("username").unwrap_or_default();
    let ask = json!({ "channel": target(me, params, "chat_id").await?, "username": name.trim_start_matches('@') });
    unchanged(me.call("channels.updateUsername", &ask).await).map_err(of_username).map(agreed)
}

pub async fn protect(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "messages.toggleNoForwards", json!({ "peer": target(me, params, "chat_id").await?, "enabled": on(params, "has_protected_content") })).await
}

pub async fn delete_after(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let seconds = params.int("message_auto_delete_time").ok_or_else(|| ApiError::bad("message_auto_delete_time is empty"))?;
    set(me, "messages.setHistoryTTL", json!({ "peer": target(me, params, "chat_id").await?, "period": seconds })).await
}

pub async fn send_as(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let sender = params.get("sender_chat_id").ok_or_else(|| ApiError::bad("sender_chat_id is empty"))?;
    set(me, "messages.saveDefaultSendAs", json!({ "peer": chat, "send_as": target_of(me, sender).await? })).await
}

pub async fn options(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut any = false;
    for (name, method) in OPTIONS.iter().filter(|o| params.get(o.0).is_some()) {
        let on = params.flag(name) != (*name == "has_visible_history");
        let mut ask = json!({ "channel": chat, "enabled": on });
        if *name == "is_forum" {
            ask["tabs"] = params.flag("has_topic_tabs").into();
            ask["sidebar"] = false.into();
        }
        set(me, method, ask).await?;
        any = true;
    }
    if params.get("show_signatures").is_some() || params.get("show_profiles").is_some() {
        let ask = json!({ "channel": chat, "signatures_enabled": params.flag("show_signatures") || params.flag("show_profiles"), "profiles_enabled": params.flag("show_profiles") });
        set(me, "channels.toggleSignatures", ask).await?;
        any = true;
    }
    if any { Ok(true.into()) } else { Err(ApiError::bad("no option was given")) }
}

pub async fn available_reactions(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = match params.text("available_reactions") {
        Some(all) if all == "all" => Value::Null,
        _ => params.whole("available_reactions")?.unwrap_or(Value::Null),
    };
    let which = match wanted.as_array().map(Vec::len) {
        None => json!({ "_": "chatReactionsAll", "allow_custom": params.flag("allow_custom_emoji") }),
        Some(0) => json!({ "_": "chatReactionsNone" }),
        Some(_) => json!({ "_": "chatReactionsSome", "reactions": reactions_in(&wanted)? }),
    };
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "available_reactions": which });
    if let Some(most) = params.int("max_reaction_count") {
        ask["reactions_limit"] = most.into();
    }
    set(me, "messages.setChatAvailableReactions", ask).await
}

pub async fn discussion_group(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ends = [json!({ "_": "inputChannelEmpty" }), json!({ "_": "inputChannelEmpty" })];
    for (end, name) in ends.iter_mut().zip(["chat_id", "linked_chat_id"]) {
        if params.get(name).is_some() {
            *end = target(me, params, name).await?.into();
        }
    }
    let [broadcast, group] = ends;
    if !broadcast.is_i64() && !group.is_i64() {
        return Err(ApiError::bad("chat_id is empty"));
    }
    set(me, "channels.setDiscussionGroup", json!({ "broadcast": broadcast, "group": group })).await
}
