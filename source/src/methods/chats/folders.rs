// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::CHANNEL_BASE;
use crate::accounts::{Account, ApiError};
use crate::methods::errors::plainly;
use crate::methods::messages::send::formatted;
use crate::methods::params::{chats_in, Params};
use crate::methods::set;
use crate::text;
use serde_json::{json, Value};
use std::rc::Rc;

const FLAGS: [(&str, &str); 8] = [
    ("include_contacts", "contacts"),
    ("include_non_contacts", "non_contacts"),
    ("include_groups", "groups"),
    ("include_channels", "broadcasts"),
    ("include_bots", "bots"),
    ("exclude_muted", "exclude_muted"),
    ("exclude_read", "exclude_read"),
    ("exclude_archived", "exclude_archived"),
];

const LISTS: [(&str, &str, &str); 3] = [("pinned_chat_ids", "pinned_peers", "pinned_chats"), ("included_chat_ids", "include_peers", "included_chats"), ("excluded_chat_ids", "exclude_peers", "excluded_chats")];
const FIRST: i64 = 2;
const LAST: i64 = 255;

fn id_of(me: &Account, peer: &Value) -> Option<i64> {
    match peer["_"].as_str() {
        Some("inputPeerSelf") => Some(me.id),
        Some("inputPeerUser") => peer["user_id"].as_i64(),
        Some("inputPeerChat") => peer["chat_id"].as_i64().map(|id| -id),
        Some("inputPeerChannel") => peer["channel_id"].as_i64().map(|id| -CHANNEL_BASE - id),
        _ => peer.as_i64(),
    }
}

fn shown(me: &Account, folder: &Value) -> Value {
    let peers = me.peers.borrow();
    let mut out = json!({ "folder_id": folder["id"], "name": folder["title"]["text"], "is_shared": folder["_"] == "dialogFilterChatlist" });
    for (name, there) in [("icon_emoji", "emoticon"), ("color", "color")] {
        if !folder[there].is_null() {
            out[name] = folder[there].clone();
        }
    }
    for (_, there, name) in LISTS {
        out[name] = folder[there].as_array().into_iter().flatten().filter_map(|p| id_of(me, p)).map(|id| peers.chat(id)).collect();
    }
    for (name, there) in FLAGS {
        out[name] = (folder[there] == true).into();
    }
    out
}

async fn all(me: &Rc<Account>) -> Result<Vec<Value>, ApiError> {
    let mut answer = me.call("messages.getDialogFilters", &json!({})).await?;
    let Value::Array(all) = answer["filters"].take() else { return Ok(Vec::new()) };
    Ok(all.into_iter().filter(|f| f["_"] != "dialogFilterDefault").collect())
}

async fn one(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.int("folder_id").ok_or_else(|| ApiError::bad("folder_id is empty"))?;
    all(me).await?.into_iter().find(|f| f["id"] == id).ok_or_else(|| ApiError::bad("folder not found"))
}

async fn save(me: &Rc<Account>, folder: Value) -> Result<Value, ApiError> {
    let answer = me.call("messages.updateDialogFilter", &json!({ "id": folder["id"], "filter": folder })).await;
    let answer = answer.map_err(|e| match e.text.rsplit(": ").next() {
        Some("FILTER_INCLUDE_EMPTY") => ApiError::bad("a folder needs at least one chat or one include_… option"),
        Some("FILTER_TITLE_EMPTY") => ApiError::bad("name is empty"),
        _ => plainly(e, ""),
    })?;
    if answer == false { Err(ApiError::bad("Telegram did not save the folder")) } else { Ok(shown(me, &folder)) }
}

pub async fn list(me: &Rc<Account>) -> Result<Value, ApiError> {
    Ok(all(me).await?.iter().map(|f| shown(me, f)).collect())
}

pub async fn make(me: &Rc<Account>, params: &Params, new: bool) -> Result<Value, ApiError> {
    let mut folder = if new {
        params.needed("name")?;
        let taken = all(me).await?;
        let id = (FIRST..=LAST).find(|id| !taken.iter().any(|f| f["id"] == *id)).ok_or_else(|| ApiError::bad("there are too many folders"))?;
        json!({ "_": "dialogFilter", "id": id, "pinned_peers": [], "include_peers": [], "exclude_peers": [] })
    } else {
        one(me, params).await?
    };
    if let Some(name) = params.text("name") {
        let (words, spans) = formatted(name, &params.text("parse_mode").unwrap_or_default(), &params.whole("entities")?.unwrap_or(Value::Null))?;
        folder["title"] = json!({ "_": "textWithEntities", "text": words, "entities": text::to_telegram(&spans, &me.peers.borrow()) });
    }
    if params.get("icon_emoji").is_some() {
        folder["emoticon"] = params.text("icon_emoji").into();
    }
    if let Some(color) = params.int("color") {
        folder["color"] = color.into();
    }
    if params.get("animate_custom_emoji").is_some() {
        folder["title_noanimate"] = (!params.flag("animate_custom_emoji")).into();
    }
    let shared = folder["_"] == "dialogFilterChatlist";
    for (name, there) in FLAGS.iter().filter(|(name, _)| !shared && params.get(name).is_some()) {
        folder[*there] = params.flag(name).into();
    }
    for (name, there, _) in LISTS.iter().filter(|l| params.all.get(l.0).is_some_and(|v| !v.is_null())) {
        folder[*there] = chats_in(me, params, name).await?.into();
    }
    save(me, folder).await
}

pub async fn chats(me: &Rc<Account>, params: &Params, add: bool) -> Result<Value, ApiError> {
    let wanted = chats_in(me, params, "chat_ids").await?;
    if wanted.is_empty() {
        return Err(ApiError::bad("chat_ids is empty"));
    }
    let mut folder = one(me, params).await?;
    for (_, there, _) in LISTS {
        let keep = |peer: &Value| id_of(me, peer).is_none_or(|id| !wanted.contains(&id) || add && there == "pinned_peers");
        if let Some(all) = folder[there].as_array_mut() {
            all.retain(keep);
        }
    }
    if add {
        let pinned: Vec<i64> = folder["pinned_peers"].as_array().into_iter().flatten().filter_map(|p| id_of(me, p)).collect();
        if let Some(all) = folder["include_peers"].as_array_mut() {
            all.extend(wanted.iter().filter(|id| !pinned.contains(id)).map(|id| Value::from(*id)));
        }
    }
    save(me, folder).await
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "messages.updateDialogFilter", json!({ "id": one(me, params).await?["id"] })).await
}

pub async fn order(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "messages.updateDialogFiltersOrder", json!({ "order": params.ids("folder_ids")? })).await
}
