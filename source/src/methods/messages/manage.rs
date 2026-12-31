// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::edit::place;
use super::history::fetch;
use super::send::{formatted, reply_to};
use crate::accounts::peers::channel_id;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::MESSAGES_AT_ONCE;
use crate::constants::names::CHAT_ACTIONS;
use crate::constants::updates::{LONGEST_WATCH, USUAL_WATCH, WATCHED_CHATS};
use crate::methods::chats::info;
use crate::methods::errors::{plainly, unchanged};
use crate::methods::params::{target, Params};
use crate::methods::table::told;
use crate::methods::{repeat, set};
use crate::text;
use serde_json::{json, Value};
use std::rc::Rc;

pub fn action_name(there: &str) -> String {
    if let Some((name, _)) = CHAT_ACTIONS.iter().find(|a| a.1 == there) {
        return name.to_string();
    }
    let short = there.trim_start_matches("sendMessage").trim_end_matches("Action");
    short.chars().fold(String::new(), |out, c| if c.is_ascii_uppercase() && !out.is_empty() { out + "_" } else { out } + &c.to_ascii_lowercase().to_string())
}

pub async fn delete(me: &Rc<Account>, params: &Params, mut ids: Vec<i64>, only: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if ids.is_empty() || ids.len() > MESSAGES_AT_ONCE {
        return Err(ApiError::bad(format!("1 to {MESSAGES_AT_ONCE} message identifiers are needed.")));
    }
    let answer = if channel_id(chat).is_some() {
        me.call("channels.deleteMessages", &json!({ "channel": chat, "id": ids })).await
    } else {
        let unsure: Vec<i64> = ids.iter().copied().filter(|id| !me.inbox.borrow().recent.knows(chat, *id)).collect();
        let found: Vec<i64> = fetch(me, chat, &unsure).await?.iter().filter_map(|m| m["id"].as_i64()).collect();
        ids.retain(|id| !unsure.contains(id) || found.contains(id));
        if ids.is_empty() {
            return if only { Err(ApiError::bad("message to delete not found")) } else { Ok(true.into()) };
        }
        let everywhere = params.get("revoke").is_none() || params.flag("revoke");
        me.call("messages.deleteMessages", &json!({ "id": ids, "revoke": everywhere })).await
    };
    let answer = answer.map_err(|e| plainly(e, "delete"))?;
    if only && answer["pts_count"] == 0 {
        return Err(ApiError::bad("message to delete not found"));
    }
    Ok(true.into())
}

pub async fn pin(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let mut ask = json!({ "peer": chat, "id": id, "silent": params.flag("disable_notification") });
    if chat > 0 && params.flag("only_for_me") {
        ask["pm_oneside"] = true.into();
    }
    let answer = unchanged(me.call("messages.updatePinnedMessage", &ask).await).map_err(|e| plainly(e, "pin"))?;
    Ok(told(me, params, &answer))
}

pub async fn unpin(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let id = match params.int("message_id") {
        Some(id) => id,
        None => {
            let (full, _) = info::full(me, chat).await?;
            full["pinned_msg_id"].as_i64().ok_or_else(|| ApiError::bad("message to unpin not found"))?
        }
    };
    unchanged(me.call("messages.updatePinnedMessage", &json!({ "peer": chat, "id": id, "unpin": true })).await).map_err(|e| plainly(e, "unpin"))?;
    Ok(true.into())
}

pub async fn unpin_all(me: &Rc<Account>, params: &Params, thread: Option<i64>) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut ask = json!({ "peer": chat });
    if let Some(thread) = thread {
        ask["top_msg_id"] = thread.into();
    }
    repeat(me, "messages.unpinAllMessages", ask).await
}

pub async fn action(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let wanted = params.text("action").unwrap_or_default().to_ascii_lowercase();
    let wanted = if wanted == "upload_audio" { "upload_voice".to_string() } else { wanted };
    let name = CHAT_ACTIONS.iter().find(|a| a.0 == wanted).ok_or_else(|| ApiError::bad("wrong parameter action in request"))?.1;
    let mut ask = json!({ "peer": chat, "action": { "_": name } });
    if wanted.starts_with("upload_") {
        ask["action"]["progress"] = 0.into();
    }
    if let Some(thread) = params.int("message_thread_id") {
        ask["top_msg_id"] = thread.into();
    }
    me.call("messages.setTyping", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn read(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let last = params.int("message_id").unwrap_or(0);
    let answer = match (channel_id(chat), params.int("message_thread_id")) {
        (_, Some(thread)) => me.call("messages.readDiscussion", &json!({ "peer": chat, "msg_id": thread, "read_max_id": last })).await,
        (Some(_), _) => me.call("channels.readHistory", &json!({ "channel": chat, "max_id": last })).await,
        _ => me.call("messages.readHistory", &json!({ "peer": chat, "max_id": last })).await,
    };
    answer.map_err(|e| plainly(e, "read"))?;
    Ok(true.into())
}

pub async fn watch(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let seconds = params.int("seconds").unwrap_or(USUAL_WATCH);
    if !(0..=LONGEST_WATCH).contains(&seconds) {
        return Err(ApiError::bad(format!("seconds must be 0 to {LONGEST_WATCH}.")));
    }
    let chat = target(me, params, "chat_id").await?;
    let place = channel_id(chat).ok_or_else(|| ApiError::bad("only supergroups and channels can be watched. Telegram sends everything of other chats by itself."))?;
    let mut inbox = me.inbox.borrow_mut();
    if seconds > 0 && !inbox.watches(place) && inbox.watched() >= WATCHED_CHATS {
        return Err(ApiError::bad(format!("{WATCHED_CHATS} chats are watched already. End one of them with seconds=0.")));
    }
    inbox.watch(place, seconds as f64);
    Ok(true.into())
}

pub async fn read_marks(me: &Rc<Account>, params: &Params, method: &str) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await? });
    if let Some(thread) = params.int("message_thread_id") {
        ask["top_msg_id"] = thread.into();
    }
    repeat(me, method, ask).await
}

pub async fn draft(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let entities = params.whole("entities")?.unwrap_or(Value::Null);
    let (words, spans) = formatted(params.whole_text("text").unwrap_or_default(), &params.text("parse_mode").unwrap_or_default(), &entities)?;
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "message": words });
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    if let (Some(reply), _) = reply_to(me, params)? {
        ask["reply_to"] = reply;
    }
    set(me, "messages.saveDraft", ask).await
}

pub async fn delete_history(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let (last, everywhere) = (params.int("max_id").unwrap_or(0), params.flag("revoke"));
    if channel_id(chat).is_some() {
        return set(me, "channels.deleteHistory", json!({ "channel": chat, "max_id": last, "for_everyone": everywhere })).await;
    }
    repeat(me, "messages.deleteHistory", json!({ "peer": chat, "max_id": last, "revoke": everywhere, "just_clear": params.flag("keep_chat") })).await
}
