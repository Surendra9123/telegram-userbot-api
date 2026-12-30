// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::history::one_message;
use super::send::{self, chat};
use super::{content, markup, media, rich};
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{SEND_LIMIT, UPLOAD_LIMIT};
use crate::files::is_old;
use crate::methods::bots::business;
use crate::methods::bots::inline::edit_inline;
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn place(me: &Rc<Account>, params: &Params) -> Result<(i64, i64), ApiError> {
    if params.get("inline_message_id").is_some() {
        return Err(ApiError::bad(if me.is_bot { "this is not possible with an inline message." } else { "inline messages belong to bots." }));
    }
    chat(me, params)?;
    Ok((target(me, params, "chat_id").await?, params.message_id()?))
}

pub async fn edited(me: &Rc<Account>, chat: i64, id: i64, answer: &Value) -> Result<Value, ApiError> {
    if business::here().is_some() {
        let found = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateBotEditBusinessMessage");
        return Ok(found.and_then(|u| me.of_business(u)).unwrap_or(Value::Bool(true)));
    }
    let is_it = |u: &&Value| u["_"].as_str().is_some_and(|n| n.starts_with("updateEdit") || n == "updateNewScheduledMessage") && u["message"]["id"] == id;
    let found = answer["updates"].as_array().into_iter().flatten().find(is_it).and_then(|u| me.message(&u["message"]));
    match found {
        Some(message) => Ok(message),
        None => one_message(me, chat, id).await?.ok_or_else(|| ApiError::new(500, "Internal Server Error: the message was changed, but Telegram did not describe it.")),
    }
}

fn planned(params: &Params, ask: &mut Value) {
    if let Some(date) = params.int("schedule_date").filter(|n| *n > 0) {
        ask["schedule_date"] = date.into();
    }
}

fn of_a_bot(params: &Params) -> bool {
    params.get("inline_message_id").is_some()
}

pub async fn change(me: &Rc<Account>, params: &Params, mut ask: Value) -> Result<Value, ApiError> {
    if of_a_bot(params) {
        return edit_inline(me, params, ask).await;
    }
    let (chat, id) = place(me, params).await?;
    ask["peer"] = chat.into();
    ask["id"] = id.into();
    planned(params, &mut ask);
    markup::put(me, params, &mut ask)?;
    let answer = me.call_within("messages.editMessage", &ask, SEND_LIMIT).await.map_err(|e| plainly(e, "edit"))?;
    edited(me, chat, id, &answer).await
}

pub async fn buttons(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    change(me, params, json!({})).await
}

async fn rich_text(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let myself = json!("me");
    let chat = params.get("chat_id").filter(|_| !of_a_bot(params)).unwrap_or(&myself);
    me.find_chat(chat).await?;
    let (message, known) = rich::in_params(me, params, chat).await?;
    let mut ask = json!({ "rich_message": message });
    match change(me, params, ask.clone()).await {
        Err(e) if is_old(&e.raw) && !known.is_empty() => {
            media::renewed(me, &mut ask, &known).await?;
            change(me, params, ask).await
        }
        other => other,
    }
}

pub async fn text(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    if params.get("rich_message").is_some() {
        return rich_text(me, params).await;
    }
    let mut ask = json!({});
    send::words(me, params, &mut ask)?;
    change(me, params, ask).await
}

pub async fn caption(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    media::caption(me, params, &mut ask)?;
    change(me, params, ask).await
}

async fn inline_content(me: &Rc<Account>, params: &Params, kind: &str, item: &Params) -> Result<Value, ApiError> {
    let mut known = Vec::new();
    let file = media::kept(me, kind, "media", item, &json!("me"), &mut known).await?;
    let mut ask = json!({ "media": { "_": if kind == "photo" { "inputMediaPhoto" } else { "inputMediaDocument" }, "id": file } });
    if item.flag("has_spoiler") {
        ask["media"]["spoiler"] = true.into();
    }
    media::caption(me, item, &mut ask)?;
    match edit_inline(me, params, ask.clone()).await {
        Err(e) if is_old(&e.raw) && !known.is_empty() => {
            media::renewed(me, &mut ask, &known).await?;
            edit_inline(me, params, ask).await
        }
        other => other,
    }
}

pub async fn content(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(Value::Object(item)) = params.whole("media")? else { return Err(ApiError::bad("media must be an object.")) };
    let item = Params { all: item, files: params.files.clone() };
    let kind = item.text("type").unwrap_or_default();
    if !["photo", "video", "animation", "audio", "document", "live_photo"].contains(&kind.as_str()) {
        return Err(ApiError::bad("type of the media must be photo, video, animation, audio, document or live_photo."));
    }
    if of_a_bot(params) {
        return inline_content(me, params, &kind, &item).await;
    }
    let (chat, id) = place(me, params).await?;
    let mut ask = json!({ "peer": chat, "id": id });
    media::caption(me, &item, &mut ask)?;
    planned(params, &mut ask);
    if params.flag("show_caption_above_media") {
        ask["invert_media"] = true.into();
    }
    markup::put(me, params, &mut ask)?;
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        me.call_within("messages.editMessage", &ask, UPLOAD_LIMIT).await
    };
    let answer = media::attempt(me, &kind, "media", &item, &chat.into(), true, send).await.map_err(|e| plainly(e, "edit"))?;
    edited(me, chat, id, &answer).await
}

pub async fn live_location(me: &Rc<Account>, params: &Params, stop: bool) -> Result<Value, ApiError> {
    let media = match stop {
        true => json!({ "_": "inputMediaGeoLive", "stopped": true, "geo_point": { "_": "inputGeoPointEmpty" } }),
        false => content::live(params, content::point(params)?),
    };
    change(me, params, json!({ "media": media })).await
}
