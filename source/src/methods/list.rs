// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::{formatted, plainly, reply_to, unchanged};
use super::text;
use super::{target, target_of, Params};
use crate::accounts::peers::channel_id;
use crate::accounts::{Account, ApiError};
use crate::util;
use serde_json::{json, Value};
use std::rc::Rc;

const FOREVER: i64 = i32::MAX as i64;

async fn set(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    unchanged(me.call(method, &ask).await).map_err(|e| plainly(e, "")).map(|_| true.into())
}

pub async fn repeat(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    while me.call(method, &ask).await.map_err(|e| plainly(e, ""))?["offset"].as_i64().unwrap_or(0) > 0 {}
    Ok(true.into())
}

fn on(params: &Params, name: &str) -> bool {
    params.get(name).is_none() || params.flag(name)
}

pub async fn archive(me: &Rc<Account>, params: &Params, folder: i64) -> Result<Value, ApiError> {
    let peer = json!({ "peer": target(me, params, "chat_id").await?, "folder_id": folder });
    set(me, "folders.editPeerFolders", json!({ "folder_peers": [peer] })).await
}

pub async fn pin(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let peer = json!({ "_": "inputDialogPeer", "peer": target(me, params, "chat_id").await? });
    set(me, "messages.toggleDialogPin", json!({ "peer": peer, "pinned": on })).await
}

pub async fn mark_unread(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let peer = json!({ "_": "inputDialogPeer", "peer": target(me, params, "chat_id").await? });
    set(me, "messages.markDialogUnread", json!({ "peer": peer, "unread": on(params, "unread") })).await
}

pub async fn mute(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let until = match (params.int("until_date"), params.int("duration")) {
        _ if !on => 0,
        (Some(date), _) if date > 0 => date.min(FOREVER),
        (_, Some(seconds)) if seconds > 0 => (util::wall() as i64).saturating_add(seconds).min(FOREVER),
        _ => FOREVER,
    };
    let peer = json!({ "_": "inputNotifyPeer", "peer": target(me, params, "chat_id").await? });
    let now = me.call("account.getNotifySettings", &json!({ "peer": peer })).await.map_err(|e| plainly(e, ""))?;
    let mut settings = json!({ "mute_until": until });
    for (name, there) in [("show_previews", "show_previews"), ("silent", "silent"), ("sound", "other_sound"), ("stories_muted", "stories_muted"), ("stories_hide_sender", "stories_hide_sender"), ("stories_sound", "stories_other_sound")] {
        if let Some(value) = now.get(there) {
            settings[name] = value.clone();
        }
    }
    set(me, "account.updateNotifySettings", json!({ "peer": peer, "settings": settings })).await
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

pub async fn delete_chat(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    match channel_id(chat) {
        Some(_) => set(me, "channels.deleteChannel", json!({ "channel": chat })).await,
        None if chat < 0 => set(me, "messages.deleteChat", json!({ "chat_id": -chat })).await,
        None => Err(ApiError::bad("a private chat is deleted with deleteChatHistory")),
    }
}

pub async fn online(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "account.updateStatus", json!({ "offline": !on(params, "online") })).await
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
    set(me, "channels.updateUsername", json!({ "channel": target(me, params, "chat_id").await?, "username": name.trim_start_matches('@') })).await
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
