// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{channel_id, chat_id_of};
use crate::accounts::{Account, ApiError};
use crate::methods::chats::list::offset;
use crate::methods::errors::{self, plainly};
use crate::methods::params::{person, target, Params};
use serde_json::{json, Value};
use std::rc::Rc;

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

const MOST: i64 = 100;

pub async fn fetch(me: &Rc<Account>, chat: i64, ids: &[i64]) -> Result<Vec<Value>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    ask(me, chat, ids.iter().map(|id| json!({ "_": "inputMessageID", "id": id })).collect()).await
}

async fn ask(me: &Rc<Account>, chat: i64, ids: Vec<Value>) -> Result<Vec<Value>, ApiError> {
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.getMessages", &json!({ "channel": chat, "id": ids })).await,
        None => me.call("messages.getMessages", &json!({ "id": ids })).await,
    };
    let mut answer = answer.map_err(|e| errors::plainly(e, ""))?;
    let Value::Array(all) = answer["messages"].take() else { return Ok(Vec::new()) };
    Ok(all.into_iter().filter(|m| m["_"] != "messageEmpty" && chat_id_of(&m["peer_id"]) == Some(chat)).collect())
}

pub async fn one_message(me: &Rc<Account>, chat: i64, id: i64) -> Result<Option<Value>, ApiError> {
    Ok(fetch(me, chat, &[id]).await?.first().and_then(|m| me.message(m)))
}

fn found(me: &Account, answer: &Value) -> Value {
    let list = answer["messages"].as_array().map_or(&[][..], Vec::as_slice);
    let all: Vec<Value> = list.iter().filter_map(|m| me.message(m)).collect();
    json!({ "total_count": answer["count"].as_i64().unwrap_or(all.len() as i64), "messages": all })
}

pub async fn history(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "limit": params.limit(MOST) });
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
    let replied = if params.get("replied_by").is_some() { params.ids("replied_by")? } else { Vec::new() };
    if !replied.is_empty() || params.flag("pinned") {
        let ids = if replied.is_empty() { vec![json!({ "_": "inputMessagePinned" })] } else { replied.iter().take(MOST as usize).map(|id| json!({ "_": "inputMessageReplyTo", "id": id })).collect() };
        return Ok(ask(me, chat, ids).await?.iter().filter_map(|m| me.message(m)).collect());
    }
    let ids = if params.get("message_ids").is_some() { params.ids("message_ids")? } else { vec![params.message_id()?] };
    if ids.is_empty() || ids.len() > MOST as usize {
        return Err(ApiError::bad(format!("1 to {MOST} message identifiers are needed")));
    }
    Ok(fetch(me, chat, &ids).await?.iter().filter_map(|m| me.message(m)).collect())
}

pub async fn search(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = params.text("filter").unwrap_or_default();
    let filter = FILTERS.iter().find(|f| f.0 == wanted).ok_or_else(|| ApiError::bad(format!("filter must be one of: {}", FILTERS[..16].iter().map(|f| f.0).collect::<Vec<_>>().join(", "))))?.1;
    let mut ask = json!({ "q": params.whole_text("query").unwrap_or_default(), "filter": { "_": format!("inputMessagesFilter{filter}") }, "limit": params.limit(MOST) });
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
    for (name, there) in [("channels_only", "broadcasts_only"), ("groups_only", "groups_only"), ("users_only", "users_only")] {
        if params.flag(name) {
            ask[there] = true.into();
        }
    }
    everywhere(me, params, "messages.searchGlobal", ask).await
}

pub async fn posts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "limit": params.limit(MOST) });
    match (params.text("hashtag"), params.whole_text("query")) {
        (Some(tag), _) => ask["hashtag"] = tag.trim_start_matches('#').into(),
        (None, Some(query)) => ask["query"] = query.into(),
        _ => return Err(ApiError::bad("query or hashtag is needed")),
    }
    if let Some(stars) = params.int("star_count").filter(|n| *n > 0) {
        ask["allow_paid_stars"] = stars.into();
    }
    everywhere(me, params, "channels.searchPosts", ask).await
}

async fn everywhere(me: &Rc<Account>, params: &Params, method: &str, mut ask: Value) -> Result<Value, ApiError> {
    let (rate, id, chat) = offset(params)?.unwrap_or_default();
    ask["offset_rate"] = rate.into();
    ask["offset_id"] = id.into();
    ask["offset_peer"] = if chat == 0 { json!({ "_": "inputPeerEmpty" }) } else { chat.into() };
    let answer = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    let mut out = found(me, &answer);
    let last = answer["messages"].as_array().and_then(|m| m.last());
    if let (Some(rate), Some(last)) = (answer["next_rate"].as_i64(), last) {
        out["next_offset"] = format!("{rate}_{}_{}", last["id"], chat_id_of(&last["peer_id"]).unwrap_or(0)).into();
    }
    Ok(out)
}
