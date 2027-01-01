// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{channel_id, chat_id_of};
use crate::accounts::{last_message, place_of, Account, ApiError};
use crate::constants::methods::PAGE;
use crate::constants::telegram::FOREVER;
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use crate::methods::set;
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

type Place = (i64, i64, i64);

pub fn offset(params: &Params) -> Result<Option<Place>, ApiError> {
    match place(params)? {
        Some((place, given)) if given.is_empty() => Ok(Some(place)),
        None => Ok(None),
        _ => Err(wrong_offset()),
    }
}

fn place(params: &Params) -> Result<Option<(Place, Vec<i64>)>, ApiError> {
    let Some(text) = params.text("offset") else { return Ok(None) };
    let parts: Vec<i64> = text.split('_').filter_map(|p| p.parse().ok()).collect();
    match parts[..] {
        [a, b, c, ref given @ ..] => Ok(Some(((a, b, c), given.to_vec()))),
        _ => Err(wrong_offset()),
    }
}

fn wrong_offset() -> ApiError {
    ApiError::bad("offset must be the next_offset of the answer before.")
}

pub async fn chats(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (mut place, mut given) = place(params)?.unwrap_or_default();
    let limit = params.limit(PAGE) + given.len() as i64;
    let mut ask = json!({ "folder_id": params.flag("archived") as i64, "offset_date": 0, "offset_id": 0, "offset_peer": { "_": "inputPeerEmpty" }, "limit": limit, "hash": 0, "exclude_pinned": params.flag("exclude_pinned") });
    if let (date @ 1.., id, chat) = place {
        ask["offset_date"] = date.into();
        ask["offset_id"] = id.into();
        ask["offset_peer"] = chat.into();
        ask["exclude_pinned"] = true.into();
    }
    let page = me.call("messages.getDialogs", &ask).await?;
    let now = utils::wall() as i64;
    let mut all = Vec::new();
    let before = given.clone();
    for dialog in page["dialogs"].as_array().into_iter().flatten().filter(|d| d["_"] == "dialog") {
        let Some(id) = chat_id_of(&dialog["peer"]).filter(|id| !before.contains(id)) else { continue };
        let mut out = json!({ "chat": me.peers.borrow().chat(id) });
        for (name, there) in [("unread_count", "unread_count"), ("unread_mention_count", "unread_mentions_count"), ("last_read_message_id", "read_inbox_max_id"), ("last_read_outgoing_message_id", "read_outbox_max_id")] {
            out[name] = dialog[there].clone();
        }
        for (name, on) in [("is_pinned", dialog["pinned"] == true), ("is_marked_as_unread", dialog["unread_mark"] == true), ("is_muted", dialog["notify_settings"]["mute_until"].as_i64().unwrap_or(0) > now)] {
            out[name] = on.into();
        }
        if let Some(message) = last_message(&page, dialog).and_then(|message| me.message(message)) {
            out["last_message"] = message;
        }
        match place_of(&page, dialog) {
            Some(here) => (place, given) = (here, Vec::new()),
            None => given.push(id),
        }
        all.push(out);
    }
    let is_more = page["_"] == "messages.dialogsSlice" && !all.is_empty();
    let mut out = json!({ "total_count": page["count"].as_i64().unwrap_or(all.len() as i64), "chats": all });
    if is_more {
        let (date, id, chat) = place;
        let parts: Vec<String> = [date, id, chat].iter().chain(&given).map(i64::to_string).collect();
        out["next_offset"] = parts.join("_").into();
    }
    Ok(out)
}

pub fn on(params: &Params, name: &str) -> bool {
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
        (_, Some(seconds)) if seconds > 0 => (utils::wall() as i64).saturating_add(seconds).min(FOREVER),
        _ => FOREVER,
    };
    notify(me, params, json!({ "mute_until": until })).await
}

pub async fn notices(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut new = json!({});
    for (name, there, same) in [("show_preview", "show_previews", true), ("is_silent", "silent", true), ("mute_stories", "stories_muted", true), ("show_story_poster", "stories_hide_sender", false)] {
        if params.get(name).is_some() {
            new[there] = (params.flag(name) == same).into();
        }
    }
    if let Some(until) = params.int("mute_until") {
        new["mute_until"] = until.clamp(0, FOREVER).into();
    }
    if new.as_object().is_some_and(|n| n.is_empty()) {
        return Err(ApiError::bad("no setting is given."));
    }
    notify(me, params, new).await
}

async fn notify(me: &Rc<Account>, params: &Params, new: Value) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let peer = match params.int("message_thread_id") {
        Some(topic) => json!({ "_": "inputNotifyForumTopic", "peer": chat, "top_msg_id": topic }),
        None => json!({ "_": "inputNotifyPeer", "peer": chat }),
    };
    let now = me.call("account.getNotifySettings", &json!({ "peer": peer })).await.map_err(|e| plainly(e, ""))?;
    let mut settings = json!({});
    for (name, there) in [("mute_until", "mute_until"), ("show_previews", "show_previews"), ("silent", "silent"), ("sound", "other_sound"), ("stories_muted", "stories_muted"), ("stories_hide_sender", "stories_hide_sender"), ("stories_sound", "stories_other_sound")] {
        if let Some(value) = now.get(there) {
            settings[name] = value.clone();
        }
    }
    new.as_object().into_iter().flatten().for_each(|(name, value)| settings[name.as_str()] = value.clone());
    set(me, "account.updateNotifySettings", json!({ "peer": peer, "settings": settings })).await
}

pub async fn delete_chat(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    match channel_id(chat) {
        Some(_) => set(me, "channels.deleteChannel", json!({ "channel": chat })).await,
        None if chat < 0 => set(me, "messages.deleteChat", json!({ "chat_id": -chat })).await,
        None => Err(ApiError::bad("a private chat is deleted with deleteChatHistory.")),
    }
}
