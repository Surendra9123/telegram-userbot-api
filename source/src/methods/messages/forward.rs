// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::history::fetch;
use super::media;
use super::send::{chat, check_reply, flags, message_of, offer, reply_to};
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{ALBUM_SPAN, MESSAGES_AT_ONCE, UPLOAD_LIMIT};
use crate::constants::texts::NO_SUCH_REPLY;
use crate::methods::errors::{friendly, plainly, unknown_number};
use crate::methods::params::{target, Params};
use crate::{text, utils};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn forward(me: &Rc<Account>, params: &Params, mut ids: Vec<i64>, copy: bool) -> Result<Vec<Value>, ApiError> {
    let what = if copy { "copy" } else { "forward" };
    let to = chat(me, params)?;
    me.find_chat(to).await?;
    let from = target(me, params, "from_chat_id").await.map_err(|e| if e.code == 400 { ApiError::bad("chat to take the message from not found") } else { e })?;
    if ids.is_empty() || ids.len() > MESSAGES_AT_ONCE {
        return Err(ApiError::bad(format!("1 to {MESSAGES_AT_ONCE} message identifiers are needed.")));
    }
    let mut ask = json!({ "from_peer": from, "to_peer": to });
    flags(params, &mut ask);
    offer(params, &mut ask)?;
    for (name, on) in [("drop_author", copy), ("drop_media_captions", params.flag("remove_caption"))] {
        if on {
            ask[name] = true.into();
        }
    }
    if let Some(start) = params.int("video_start_timestamp") {
        ask["video_timestamp"] = start.into();
    }
    let (reply, optional) = reply_to(me, params)?;
    let replies = params.get("reply_parameters").is_some() || params.get("reply_to_message_id").is_some();
    match reply {
        Some(reply) if replies => {
            check_reply(me, params, to).await?;
            ask["reply_to"] = reply;
        }
        _ => {
            if let Some(topic) = params.int("direct_messages_topic_id") {
                ask["reply_to"] = json!({ "_": "inputReplyToMonoForum", "monoforum_peer_id": topic });
            }
            if let Some(thread) = params.int("message_thread_id") {
                ask["top_msg_id"] = thread.into();
            }
        }
    }
    let mut checked = false;
    loop {
        let numbers: Vec<i64> = ids.iter().map(|_| utils::random_id()).collect();
        ask["id"] = json!(ids);
        ask["random_id"] = json!(numbers);
        let e = match me.call_within("messages.forwardMessages", &ask, UPLOAD_LIMIT).await {
            Ok(answer) => {
                let sent: Vec<Value> = numbers.iter().filter_map(|n| message_of(me, &answer, *n)).collect();
                return if sent.is_empty() { Err(unknown_number()) } else { Ok(sent) };
            }
            Err(e) => e,
        };
        if optional && ask["reply_to"].is_object() && NO_SUCH_REPLY.iter().any(|n| e.text.ends_with(n)) {
            if let Some(ask) = ask.as_object_mut() {
                ask.remove("reply_to");
            }
        } else if ids.len() > 1 && !checked && ["MESSAGE_ID_INVALID", "MESSAGE_IDS_EMPTY"].iter().any(|n| e.text.ends_with(n)) {
            checked = true;
            let found = fetch(me, from, &ids).await?;
            ids.retain(|id| found.iter().any(|m| m["id"] == *id && m["_"] == "message" && m["noforwards"] != true));
            if ids.is_empty() {
                return Err(plainly(e, what));
            }
        } else if e.text.ends_with("REPLY_MESSAGE_ID_INVALID") || e.text.ends_with("REPLY_TO_INVALID") {
            return Err(friendly(e, "text"));
        } else {
            return Err(plainly(e, what));
        }
    }
}

pub async fn copy(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.message_id()?;
    let new_caption = params.all.get("caption").is_some_and(|c| !c.is_null());
    let with_buttons = params.get("reply_markup").is_some();
    if new_caption || with_buttons {
        let to = chat(me, params)?;
        let from = target(me, params, "from_chat_id").await?;
        let found = fetch(me, from, &[id]).await?.into_iter().next().ok_or_else(|| ApiError::bad("message to copy not found"))?;
        let media = same_media(&found["media"]);
        let only_text = ["messageMediaEmpty", "messageMediaWebPage"].iter().any(|n| found["media"]["_"] == *n) || found["media"].is_null();
        if found["noforwards"] == true && (media.is_some() || with_buttons) {
            return Err(ApiError::bad("message can't be copied"));
        }
        if media.is_some() || with_buttons && only_text {
            let mut ask = json!({});
            if new_caption {
                media::caption(me, params, &mut ask)?;
            } else {
                let spans = text::given(&text::from_telegram(&found["entities"], &me.peers.borrow()));
                ask["message"] = found["message"].clone();
                ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
            }
            me.find_chat(to).await?;
            let sent = match media {
                Some(media) => {
                    ask["media"] = media;
                    media::sent(me, params, ask, "media").await?
                }
                None => media::sent_with(me, params, "messages.sendMessage", ask, "text").await?,
            };
            return Ok(if params.flag("return_messages") { sent } else { json!({ "message_id": sent["message_id"] }) });
        }
        if with_buttons {
            return Err(ApiError::bad("only a text or a file can be copied with other buttons."));
        }
    }
    let sent = forward(me, params, vec![id], true).await?;
    Ok(numbers(params, sent)[0].take())
}

pub fn same_media(media: &Value) -> Option<Value> {
    let (kind, input, found) = match media["_"].as_str()? {
        "messageMediaPhoto" => ("inputMediaPhoto", "inputPhoto", &media["photo"]),
        "messageMediaDocument" => ("inputMediaDocument", "inputDocument", &media["document"]),
        _ => return None,
    };
    found["access_hash"].as_i64()?;
    let mut out = json!({ "_": kind, "id": { "_": input, "id": found["id"], "access_hash": found["access_hash"], "file_reference": found["file_reference"] } });
    if media["spoiler"] == true {
        out["spoiler"] = true.into();
    }
    Some(out)
}

pub fn numbers(params: &Params, sent: Vec<Value>) -> Value {
    if params.flag("return_messages") {
        return sent.into();
    }
    sent.iter().map(|m| json!({ "message_id": m["message_id"] })).collect()
}

pub async fn forward_one(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    forward(me, params, vec![params.message_id()?], false).await.map(|mut sent| sent.swap_remove(0))
}

pub async fn album_of(me: &Rc<Account>, params: &Params, chat: i64) -> Result<Vec<Value>, ApiError> {
    let id = params.message_id()?;
    let around: Vec<i64> = ((id - ALBUM_SPAN + 1).max(1)..id + ALBUM_SPAN).collect();
    let mut found = fetch(me, chat, &around).await?;
    let group = found.iter().find(|m| m["id"] == id).ok_or_else(|| ApiError::bad("message not found"))?["grouped_id"].clone();
    found.retain(|m| m["id"] == id || !group.is_null() && m["grouped_id"] == group);
    Ok(found)
}

pub async fn album(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    Ok(album_of(me, params, chat).await?.iter().filter_map(|m| me.message(m)).collect())
}

pub async fn forward_album(me: &Rc<Account>, params: &Params, copy: bool) -> Result<Value, ApiError> {
    let from = target(me, params, "from_chat_id").await?;
    let ids = album_of(me, params, from).await?.iter().filter_map(|m| m["id"].as_i64()).collect();
    forward(me, params, ids, copy).await.map(|sent| numbers(params, sent))
}

pub async fn forward_many(me: &Rc<Account>, params: &Params, copy: bool) -> Result<Value, ApiError> {
    forward(me, params, params.ids("message_ids")?, copy).await.map(|sent| numbers(params, sent))
}
