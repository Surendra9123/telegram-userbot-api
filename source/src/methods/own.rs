// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::find::user;
use super::send::{plainly, unchanged};
use super::{fetch, media, people, person, target, Params};
use crate::accounts::peers::{channel_id, chat_id_of, id_in};
use crate::accounts::{Account, ApiError};
use crate::schema::encode::number;
use crate::util;
use serde_json::{json, Value};
use std::rc::Rc;

const MOST: i64 = 100;
const LIMIT: f64 = 60.0;

const FILTERS: [(&str, &str); 17] = [
    ("photo", "Photos"),
    ("video", "Video"),
    ("photo_video", "PhotoVideo"),
    ("document", "Document"),
    ("url", "Url"),
    ("animation", "Gif"),
    ("voice", "Voice"),
    ("audio", "Music"),
    ("chat_photo", "ChatPhotos"),
    ("voice_or_video_note", "RoundVoice"),
    ("video_note", "RoundVideo"),
    ("mention", "MyMentions"),
    ("location", "Geo"),
    ("contact", "Contacts"),
    ("pinned", "Pinned"),
    ("poll", "Poll"),
    ("", "Empty"),
];

fn limit(params: &Params) -> i64 {
    params.int("limit").unwrap_or(MOST).clamp(1, MOST)
}

fn offset(params: &Params) -> Result<Option<(i64, i64, i64)>, ApiError> {
    let Some(text) = params.text("offset") else { return Ok(None) };
    let parts: Vec<i64> = text.split('_').filter_map(|p| p.parse().ok()).collect();
    match parts[..] {
        [a, b, c] => Ok(Some((a, b, c))),
        _ => Err(ApiError::bad("offset must be the next_offset of the answer before")),
    }
}

pub async fn chats(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (limit, start) = (limit(params), offset(params)?);
    let mut ask = json!({ "folder_id": params.flag("archived") as i64, "offset_date": 0, "offset_id": 0, "offset_peer": { "_": "inputPeerEmpty" }, "limit": limit, "hash": 0 });
    if let Some((date, id, chat)) = start {
        ask["offset_date"] = date.into();
        ask["offset_id"] = id.into();
        ask["offset_peer"] = chat.into();
        ask["exclude_pinned"] = true.into();
    }
    let page = me.call("messages.getDialogs", &ask).await?;
    let now = util::wall() as i64;
    let (mut all, mut next) = (Vec::new(), Value::Null);
    let dialogs: Vec<&Value> = page["dialogs"].as_array().into_iter().flatten().filter(|d| d["_"] == "dialog").collect();
    for dialog in &dialogs {
        let Some(id) = chat_id_of(&dialog["peer"]) else { continue };
        let last = page["messages"].as_array().into_iter().flatten().find(|m| m["peer_id"] == dialog["peer"] && m["id"] == dialog["top_message"]);
        let mut out = json!({ "chat": me.peers.borrow().chat(id) });
        for (name, there) in [("unread_count", "unread_count"), ("unread_mention_count", "unread_mentions_count"), ("last_read_message_id", "read_inbox_max_id"), ("last_read_outgoing_message_id", "read_outbox_max_id")] {
            out[name] = dialog[there].clone();
        }
        for (name, on) in [("is_pinned", dialog["pinned"] == true), ("is_marked_as_unread", dialog["unread_mark"] == true), ("is_muted", dialog["notify_settings"]["mute_until"].as_i64().unwrap_or(0) > now)] {
            out[name] = on.into();
        }
        if let Some(message) = last {
            next = format!("{}_{}_{id}", message["date"], message["id"]).into();
            if let Some(message) = me.message(message) {
                out["last_message"] = message;
            }
        }
        all.push(out);
    }
    let mut out = json!({ "total_count": page["count"].as_i64().unwrap_or(all.len() as i64), "chats": all });
    if page["_"] == "messages.dialogsSlice" && !dialogs.is_empty() && next.is_string() {
        out["next_offset"] = next;
    }
    Ok(out)
}

fn found(me: &Account, answer: &Value) -> Value {
    let list = answer["messages"].as_array().map_or(&[][..], Vec::as_slice);
    let all: Vec<Value> = list.iter().filter_map(|m| me.message(m)).collect();
    json!({ "total_count": answer["count"].as_i64().unwrap_or(all.len() as i64), "messages": all })
}

pub async fn history(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "limit": limit(params) });
    for name in ["offset_id", "offset_date", "add_offset", "min_id", "max_id"] {
        ask[name] = params.int(name).unwrap_or(0).into();
    }
    let method = match params.int("message_thread_id") {
        Some(thread) => {
            ask["msg_id"] = thread.into();
            "messages.getReplies"
        }
        None => "messages.getHistory",
    };
    let answer = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(found(me, &answer))
}

pub async fn messages(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let ids = if params.get("message_ids").is_some() { params.ids("message_ids")? } else { vec![params.message_id()?] };
    if ids.is_empty() || ids.len() > MOST as usize {
        return Err(ApiError::bad(format!("1 to {MOST} message identifiers are needed")));
    }
    Ok(fetch(me, chat, &ids).await?.iter().filter_map(|m| me.message(m)).collect())
}

pub async fn search(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = params.text("filter").unwrap_or_default();
    let filter = FILTERS.iter().find(|f| f.0 == wanted).ok_or_else(|| ApiError::bad(format!("filter must be one of: {}", FILTERS[..16].iter().map(|f| f.0).collect::<Vec<_>>().join(", "))))?.1;
    let mut ask = json!({ "q": params.whole_text("query").unwrap_or_default(), "filter": { "_": format!("inputMessagesFilter{filter}") }, "limit": limit(params) });
    for name in ["min_date", "max_date"] {
        ask[name] = params.int(name).unwrap_or(0).into();
    }
    if params.get("chat_id").is_some() {
        ask["peer"] = target(me, params, "chat_id").await?.into();
        for name in ["offset_id", "add_offset", "min_id", "max_id"] {
            ask[name] = params.int(name).unwrap_or(0).into();
        }
        if params.get("from_user_id").is_some() {
            ask["from_id"] = person(me, params, "from_user_id").await?.into();
        }
        if let Some(thread) = params.int("message_thread_id") {
            ask["top_msg_id"] = thread.into();
        }
        let answer = me.call("messages.search", &ask).await.map_err(|e| plainly(e, ""))?;
        return Ok(found(me, &answer));
    }
    let (rate, id, chat) = offset(params)?.unwrap_or_default();
    ask["offset_rate"] = rate.into();
    ask["offset_id"] = id.into();
    ask["offset_peer"] = if chat == 0 { json!({ "_": "inputPeerEmpty" }) } else { chat.into() };
    let answer = me.call("messages.searchGlobal", &ask).await?;
    let mut out = found(me, &answer);
    let last = answer["messages"].as_array().and_then(|m| m.last());
    if let (Some(rate), Some(last)) = (answer["next_rate"].as_i64(), last) {
        out["next_offset"] = format!("{rate}_{}_{}", last["id"], chat_id_of(&last["peer_id"]).unwrap_or(0)).into();
    }
    Ok(out)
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

pub async fn create(me: &Rc<Account>, params: &Params, kind: &str) -> Result<Value, ApiError> {
    let title = params.text("title").ok_or_else(|| ApiError::bad("title must be non-empty"))?;
    let (answer, left) = if kind == "group" {
        let mut answer = me.call("messages.createChat", &json!({ "users": people(me, params).await?, "title": title })).await.map_err(|e| plainly(e, ""))?;
        let left: Vec<Value> = answer["missing_invitees"].as_array().into_iter().flatten().map(|m| m["user_id"].clone()).collect();
        (answer["updates"].take(), left)
    } else {
        let mut ask = json!({ "title": title, "about": params.whole_text("description").unwrap_or_default(), "forum": params.flag("is_forum") });
        ask[if kind == "channel" { "broadcast" } else { "megagroup" }] = true.into();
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

pub async fn contacts(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("contacts.getContacts", &json!({ "hash": 0 })).await?;
    Ok(answer["users"].as_array().into_iter().flatten().map(|u| user(me, u)).collect())
}

pub async fn add_contact(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let text = |name: &str| params.text(name).unwrap_or_default();
    let first = params.text("first_name").ok_or_else(|| ApiError::bad("first_name is empty"))?;
    if params.get("user_id").is_some() {
        let id = person(me, params, "user_id").await?;
        let ask = json!({ "id": id, "first_name": first, "last_name": text("last_name"), "phone": text("phone_number"), "add_phone_privacy_exception": params.flag("share_phone_number") });
        me.call("contacts.addContact", &ask).await.map_err(|e| plainly(e, ""))?;
        return Ok(me.peers.borrow().user(id));
    }
    let phone = params.text("phone_number").ok_or_else(|| ApiError::bad("user_id or phone_number is needed"))?;
    let entry = json!({ "_": "inputPhoneContact", "client_id": util::random_id(), "phone": phone, "first_name": first, "last_name": text("last_name") });
    let answer = me.call("contacts.importContacts", &json!({ "contacts": [entry] })).await?;
    match answer["users"].as_array().and_then(|u| u.first()) {
        Some(found) => Ok(user(me, found)),
        None => Err(ApiError::bad("this phone number has no Telegram account, or it cannot be found by number")),
    }
}

pub async fn delete_contacts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    me.call("contacts.deleteContacts", &json!({ "id": people(me, params).await? })).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn block(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let who = person(me, params, "user_id").await?;
    me.call(if on { "contacts.block" } else { "contacts.unblock" }, &json!({ "id": who })).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn common(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "user_id": person(me, params, "user_id").await?, "max_id": 0, "limit": limit(params) });
    let answer = me.call("messages.getCommonChats", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    Ok(answer["chats"].as_array().into_iter().flatten().filter_map(id_in).map(|id| peers.chat(id)).collect())
}

pub async fn name(me: &Rc<Account>) -> Result<Value, ApiError> {
    me.call("users.getUsers", &json!({ "id": ["me"] })).await?;
    let user = me.peers.borrow().user(me.id);
    let parts: Vec<&str> = ["first_name", "last_name"].iter().filter_map(|n| user[*n].as_str()).filter(|n| !n.is_empty()).collect();
    Ok(json!({ "name": parts.join(" ") }))
}

pub async fn about(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("users.getFullUser", &json!({ "id": "me" })).await?;
    Ok(answer["full_user"]["about"].as_str().unwrap_or("").into())
}

pub async fn set_name(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    if let Some(first) = params.text("first_name").or(params.text("name")) {
        ask["first_name"] = first.into();
    }
    let last = params.all.get("last_name").and_then(Value::as_str);
    if let Some(last) = last.or(params.text("name").map(|_| "")) {
        ask["last_name"] = last.into();
    }
    if ask.as_object().is_some_and(|a| a.is_empty()) {
        return Err(ApiError::bad("name is empty"));
    }
    me.call("account.updateProfile", &ask).await?;
    Ok(true.into())
}

pub async fn set_about(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let about = ["description", "short_description", "bio"].iter().find_map(|n| params.whole_text(n)).unwrap_or_default();
    me.call("account.updateProfile", &json!({ "about": about })).await?;
    Ok(true.into())
}

pub async fn set_username(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("username").unwrap_or_default();
    unchanged(me.call("account.updateUsername", &json!({ "username": name.trim_start_matches('@') })).await)?;
    Ok(true.into())
}

pub async fn set_photo(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = match params.text("photo") {
        Some(text) if text.starts_with('{') => params.whole("photo")?,
        _ => params.get("photo").filter(|p| p.is_object()).cloned(),
    };
    let inner = given.map(|g| Params { all: g.as_object().cloned().unwrap_or_default(), files: params.files.clone() });
    let photo = media::picture(me, inner.as_ref().unwrap_or(params), "photo").await?;
    if photo["file"].is_object() {
        me.call_within("photos.uploadProfilePhoto", &json!({ "file": photo["file"] }), LIMIT).await?;
    } else {
        me.call_within("photos.updateProfilePhoto", &json!({ "id": photo["id"] }), LIMIT).await?;
    }
    Ok(true.into())
}

pub async fn remove_photo(me: &Rc<Account>) -> Result<Value, ApiError> {
    let found = me.call("photos.getUserPhotos", &json!({ "user_id": "me", "offset": 0, "max_id": 0, "limit": 1 })).await?;
    if let Some(photo) = found["photos"].as_array().and_then(|p| p.first()).filter(|p| number(&p["access_hash"]).is_some()) {
        let id = json!({ "_": "inputPhoto", "id": photo["id"], "access_hash": photo["access_hash"], "file_reference": photo["file_reference"] });
        me.call("photos.deletePhotos", &json!({ "id": [id] })).await?;
    }
    Ok(true.into())
}
