// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::media;
use super::send::{self, chat, check_reply, flags, formatted, friendly, message_of, plainly, reply_to, unchanged, unknown_number, NO_REPLY};
use super::text;
use super::{fetch, one_message, target, Params};
use crate::accounts::peers::channel_id;
use crate::accounts::{Account, ApiError};
use crate::schema::encode::number;
use crate::util;
use serde_json::{json, Value};
use std::rc::Rc;

const LIMIT: f64 = 30.0;
const FILE_LIMIT: f64 = 120.0;
const MOST: usize = 100;
const MOST_IN_ALBUM: i64 = 10;

const ACTIONS: [(&str, &str); 14] = [
    ("typing", "sendMessageTypingAction"),
    ("cancel", "sendMessageCancelAction"),
    ("record_video", "sendMessageRecordVideoAction"),
    ("record_voice", "sendMessageRecordAudioAction"),
    ("record_audio", "sendMessageRecordAudioAction"),
    ("record_video_note", "sendMessageRecordRoundAction"),
    ("choose_sticker", "sendMessageChooseStickerAction"),
    ("find_location", "sendMessageGeoLocationAction"),
    ("choose_contact", "sendMessageChooseContactAction"),
    ("upload_photo", "sendMessageUploadPhotoAction"),
    ("upload_video", "sendMessageUploadVideoAction"),
    ("upload_document", "sendMessageUploadDocumentAction"),
    ("upload_video_note", "sendMessageUploadRoundAction"),
    ("upload_voice", "sendMessageUploadAudioAction"),
];

pub fn action_name(there: &str) -> String {
    if let Some((name, _)) = ACTIONS.iter().find(|a| a.1 == there) {
        return name.to_string();
    }
    let short = there.trim_start_matches("sendMessage").trim_end_matches("Action");
    short.chars().fold(String::new(), |out, c| if c.is_ascii_uppercase() && !out.is_empty() { out + "_" } else { out } + &c.to_ascii_lowercase().to_string())
}

async fn place(me: &Rc<Account>, params: &Params) -> Result<(i64, i64), ApiError> {
    if params.get("inline_message_id").is_some() {
        return Err(ApiError::bad("inline messages belong to bots"));
    }
    chat(params)?;
    Ok((target(me, params, "chat_id").await?, params.message_id()?))
}

async fn edited(me: &Rc<Account>, chat: i64, id: i64, answer: &Value) -> Result<Value, ApiError> {
    let is_it = |u: &&Value| u["_"].as_str().is_some_and(|n| n.starts_with("updateEdit")) && u["message"]["id"] == id;
    let found = answer["updates"].as_array().into_iter().flatten().find(is_it).and_then(|u| me.message(&u["message"]));
    match found {
        Some(message) => Ok(message),
        None => one_message(me, chat, id).await?.ok_or_else(|| ApiError::new(500, "Internal Server Error: the message was changed, but Telegram did not describe it")),
    }
}

async fn change(me: &Rc<Account>, params: &Params, mut ask: Value) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    ask["peer"] = chat.into();
    ask["id"] = id.into();
    let answer = me.call_within("messages.editMessage", &ask, LIMIT).await.map_err(|e| plainly(e, "edit"))?;
    edited(me, chat, id, &answer).await
}

pub async fn text(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let entities = params.whole("entities")?.unwrap_or(Value::Null);
    let words = params.whole_text("text").ok_or_else(|| ApiError::bad("message text is empty"))?;
    let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
    if words.is_empty() {
        return Err(ApiError::bad("message text is empty"));
    }
    let mut ask = json!({});
    send::preview(params, &words, &spans, &mut ask)?;
    ask["message"] = words.into();
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    change(me, params, ask).await
}

pub async fn caption(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    media::caption(me, params, &mut ask)?;
    change(me, params, ask).await
}

pub async fn content(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let Some(Value::Object(item)) = params.whole("media")? else { return Err(ApiError::bad("media must be an object")) };
    let item = Params { all: item, files: params.files.clone() };
    let kind = item.text("type").unwrap_or_default();
    if !["photo", "video", "animation", "audio", "document"].contains(&kind.as_str()) {
        return Err(ApiError::bad("type of the media must be photo, video, animation, audio or document"));
    }
    let mut ask = json!({ "peer": chat, "id": id });
    media::caption(me, &item, &mut ask)?;
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        me.call_within("messages.editMessage", &ask, FILE_LIMIT).await
    };
    let answer = media::attempt(me, &kind, "media", &item, &chat.into(), send).await.map_err(|e| plainly(e, "edit"))?;
    edited(me, chat, id, &answer).await
}

pub async fn live_location(me: &Rc<Account>, params: &Params, stop: bool) -> Result<Value, ApiError> {
    let media = match stop {
        true => json!({ "_": "inputMediaGeoLive", "stopped": true, "geo_point": { "_": "inputGeoPointEmpty" } }),
        false => super::other::live(params, super::other::point(params)?),
    };
    change(me, params, json!({ "media": media })).await
}

pub async fn checklist(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let media = super::other::todo(me, params)?;
    change(me, params, json!({ "media": media })).await
}

pub async fn stop_poll(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let empty = json!({ "_": "textWithEntities", "text": "", "entities": [] });
    let poll = json!({ "_": "poll", "id": 0, "closed": true, "question": empty, "answers": [], "hash": 0 });
    let ask = json!({ "peer": chat, "id": id, "message": "", "media": { "_": "inputMediaPoll", "poll": poll } });
    let answer = me.call("messages.editMessage", &ask).await.map_err(|e| match e.text.ends_with("MESSAGE_NOT_MODIFIED") {
        true => ApiError::bad("poll has already been closed"),
        false => plainly(e, "edit"),
    })?;
    poll_in(me, chat, id, &answer).await
}

pub async fn poll_in(me: &Rc<Account>, chat: i64, id: i64, answer: &Value) -> Result<Value, ApiError> {
    if let Some(update) = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateMessagePoll" && u["poll"].is_object()) {
        let whole = me.inbox.borrow_mut().recent.poll(update);
        return Ok(super::describe::poll(&whole, &me.peers.borrow()));
    }
    let mut message = one_message(me, chat, id).await?.unwrap_or(Value::Null);
    match message["poll"].take() {
        Value::Null => Err(ApiError::bad("message with poll not found")),
        poll => Ok(poll),
    }
}

pub async fn delete(me: &Rc<Account>, params: &Params, mut ids: Vec<i64>, only: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if ids.is_empty() || ids.len() > MOST {
        return Err(ApiError::bad(format!("1 to {MOST} message identifiers are needed")));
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

pub async fn forward(me: &Rc<Account>, params: &Params, mut ids: Vec<i64>, copy: bool) -> Result<Vec<Value>, ApiError> {
    let what = if copy { "copy" } else { "forward" };
    let to = chat(params)?;
    me.find_chat(to).await?;
    let from = target(me, params, "from_chat_id").await.map_err(|e| if e.code == 400 { ApiError::bad("chat to take the message from not found") } else { e })?;
    if ids.is_empty() || ids.len() > MOST {
        return Err(ApiError::bad(format!("1 to {MOST} message identifiers are needed")));
    }
    let mut ask = json!({ "from_peer": from, "to_peer": to });
    flags(params, &mut ask);
    for (name, on) in [("drop_author", copy), ("drop_media_captions", copy && params.flag("remove_caption"))] {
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
            if let Some(thread) = params.int("message_thread_id") {
                ask["top_msg_id"] = thread.into();
            }
        }
    }
    let mut checked = false;
    loop {
        let numbers: Vec<i64> = ids.iter().map(|_| util::random_id()).collect();
        ask["id"] = json!(ids);
        ask["random_id"] = json!(numbers);
        let e = match me.call_within("messages.forwardMessages", &ask, FILE_LIMIT).await {
            Ok(answer) => {
                let sent: Vec<Value> = numbers.iter().filter_map(|n| message_of(me, &answer, *n)).collect();
                return if sent.is_empty() { Err(unknown_number()) } else { Ok(sent) };
            }
            Err(e) => e,
        };
        if optional && ask["reply_to"].is_object() && NO_REPLY.iter().any(|n| e.text.ends_with(n)) {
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
    if new_caption {
        let from = target(me, params, "from_chat_id").await?;
        let found = fetch(me, from, &[id]).await?.into_iter().next().ok_or_else(|| ApiError::bad("message to copy not found"))?;
        if let Some(media) = same_media(&found["media"]) {
            if found["noforwards"] == true {
                return Err(ApiError::bad("message can't be copied"));
            }
            let mut ask = json!({ "media": media });
            media::caption(me, params, &mut ask)?;
            me.find_chat(chat(params)?).await?;
            return media::sent(me, params, ask, "media").await.map(|m| json!({ "message_id": m["message_id"] }));
        }
    }
    let sent = forward(me, params, vec![id], true).await?;
    Ok(json!({ "message_id": sent[0]["message_id"] }))
}

fn same_media(media: &Value) -> Option<Value> {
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

pub fn numbers(sent: Vec<Value>) -> Value {
    sent.iter().map(|m| json!({ "message_id": m["message_id"] })).collect()
}

pub async fn pin(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let mut ask = json!({ "peer": chat, "id": id, "silent": params.flag("disable_notification") });
    if chat > 0 && params.flag("only_for_me") {
        ask["pm_oneside"] = true.into();
    }
    unchanged(me.call("messages.updatePinnedMessage", &ask).await).map_err(|e| plainly(e, "pin"))?;
    Ok(true.into())
}

pub async fn unpin(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let id = match params.int("message_id") {
        Some(id) => id,
        None => {
            let (full, _) = super::chats::full(me, chat).await?;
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
    super::repeat(me, "messages.unpinAllMessages", ask).await
}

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
        _ => Err(ApiError::bad("type of a reaction must be emoji, custom_emoji or paid")),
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
    let who = super::person(me, params, name).await?;
    if all {
        me.call("messages.deleteParticipantReactions", &json!({ "peer": chat, "participant": who })).await
    } else {
        me.call("messages.deleteParticipantReaction", &json!({ "peer": chat, "msg_id": params.message_id()?, "participant": who })).await
    }
    .map_err(|e| plainly(e, "delete reactions"))?;
    Ok(true.into())
}

pub async fn action(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let wanted = params.text("action").unwrap_or_default().to_ascii_lowercase();
    let wanted = if wanted == "upload_audio" { "upload_voice".to_string() } else { wanted };
    let name = ACTIONS.iter().find(|a| a.0 == wanted).ok_or_else(|| ApiError::bad("wrong parameter action in request"))?.1;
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

pub async fn vote(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let wanted = params.ids("option_ids")?;
    let found = fetch(me, chat, &[id]).await?.into_iter().next().ok_or_else(|| ApiError::bad("message with poll not found"))?;
    let options = found["media"]["poll"]["answers"].as_array().ok_or_else(|| ApiError::bad("message with poll not found"))?;
    let pick = |n: &i64| usize::try_from(*n).ok().and_then(|n| options.get(n)).map(|o| o["option"].clone()).ok_or_else(|| ApiError::bad(format!("the poll has no option {n}")));
    let picked: Vec<Value> = wanted.iter().map(pick).collect::<Result<_, _>>()?;
    let answer = me.call("messages.sendVote", &json!({ "peer": chat, "msg_id": id, "options": picked })).await.map_err(|e| plainly(e, "vote in"))?;
    poll_in(me, chat, id, &answer).await
}

pub async fn forward_one(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    forward(me, params, vec![params.message_id()?], false).await.map(|mut sent| sent.swap_remove(0))
}

pub async fn album_of(me: &Rc<Account>, params: &Params, chat: i64) -> Result<Vec<Value>, ApiError> {
    let id = params.message_id()?;
    let around: Vec<i64> = ((id - MOST_IN_ALBUM + 1).max(1)..id + MOST_IN_ALBUM).collect();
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
    forward(me, params, ids, copy).await.map(numbers)
}

pub async fn forward_many(me: &Rc<Account>, params: &Params, copy: bool) -> Result<Value, ApiError> {
    forward(me, params, params.ids("message_ids")?, copy).await.map(numbers)
}
