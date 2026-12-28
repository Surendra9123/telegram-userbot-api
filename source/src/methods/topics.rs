// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::{plainly, unchanged};
use super::{target, Params};
use crate::accounts::{Account, ApiError};
use crate::util;
use serde_json::{json, Map, Value};
use std::rc::Rc;

const GENERAL: i64 = 1;
const MOST: i64 = 100;

pub fn icon(from: &Value) -> Value {
    let mut out = Map::new();
    for (name, there) in [("name", "title"), ("icon_color", "icon_color")] {
        if !from[there].is_null() {
            out.insert(name.into(), from[there].clone());
        }
    }
    if let Some(emoji) = from["icon_emoji_id"].as_i64() {
        out.insert("icon_custom_emoji_id".into(), if emoji == 0 { "".into() } else { emoji.to_string().into() });
    }
    if from["title_missing"] == true {
        out.insert("is_name_implicit".into(), true.into());
    }
    Value::Object(out)
}

fn thread(params: &Params) -> Result<i64, ApiError> {
    params.int("message_thread_id").filter(|n| *n > 0).ok_or_else(|| ApiError::bad("message_thread_id is empty"))
}

fn emoji(params: &Params) -> Option<i64> {
    params.all.get("icon_custom_emoji_id").filter(|v| !v.is_null()).map(|_| params.int("icon_custom_emoji_id").unwrap_or(0))
}

pub async fn create(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let random_id = util::random_id();
    let mut ask = json!({ "peer": chat, "title": params.text("name").ok_or_else(|| ApiError::bad("name is empty"))?, "random_id": random_id });
    if let Some(color) = params.int("icon_color") {
        ask["icon_color"] = color.into();
    }
    if let Some(emoji) = emoji(params).filter(|n| *n != 0) {
        ask["icon_emoji_id"] = emoji.into();
    }
    let answer = me.call("messages.createForumTopic", &ask).await.map_err(|e| plainly(e, ""))?;
    let made = answer["updates"].as_array().into_iter().flatten().map(|u| &u["message"]).find(|m| m["action"]["_"] == "messageActionTopicCreate");
    let made = made.ok_or_else(|| ApiError::new(500, "Internal Server Error: the topic was created, but Telegram did not describe it"))?;
    let mut out = icon(&made["action"]);
    out["message_thread_id"] = made["id"].clone();
    Ok(out)
}

async fn change(me: &Rc<Account>, params: &Params, topic: i64, more: Value) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "topic_id": topic });
    if let (Some(ask), Value::Object(more)) = (ask.as_object_mut(), more) {
        ask.extend(more);
    }
    me.call("messages.editForumTopic", &ask).await.map_err(|e| match e.text.ends_with("TOPIC_NOT_MODIFIED") {
        true => ApiError::bad("TOPIC_NOT_MODIFIED"),
        false => plainly(e, ""),
    })?;
    Ok(true.into())
}

pub async fn edit(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut more = json!({});
    if let Some(name) = params.text("name") {
        more["title"] = name.into();
    }
    if let Some(emoji) = emoji(params) {
        more["icon_emoji_id"] = emoji.into();
    }
    change(me, params, thread(params)?, more).await
}

pub async fn general(me: &Rc<Account>, params: &Params, what: &str) -> Result<Value, ApiError> {
    let more = match what {
        "edit" => json!({ "title": params.text("name").ok_or_else(|| ApiError::bad("name is empty"))? }),
        "close" => json!({ "closed": true }),
        "reopen" => json!({ "closed": false }),
        "hide" => json!({ "hidden": true }),
        _ => json!({ "hidden": false }),
    };
    change(me, params, GENERAL, more).await
}

pub async fn close(me: &Rc<Account>, params: &Params, closed: bool) -> Result<Value, ApiError> {
    change(me, params, thread(params)?, json!({ "closed": closed })).await
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "top_msg_id": thread(params)? });
    loop {
        let answer = unchanged(me.call("messages.deleteTopicHistory", &ask).await).map_err(|e| plainly(e, "delete"))?;
        if answer["offset"].as_i64().unwrap_or(0) <= 0 {
            return Ok(true.into());
        }
    }
}

pub async fn unpin(me: &Rc<Account>, params: &Params, general: bool) -> Result<Value, ApiError> {
    let thread = if general { GENERAL } else { thread(params)? };
    super::edit::unpin_all(me, params, Some(thread)).await
}

pub async fn list(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let number = |name: &str| params.int(name).unwrap_or(0);
    let mut ask = json!({ "peer": chat, "offset_date": number("offset_date"), "offset_id": number("offset_id"), "offset_topic": number("offset_topic"), "limit": params.int("limit").unwrap_or(MOST).clamp(1, MOST) });
    if let Some(query) = params.text("query") {
        ask["q"] = query.into();
    }
    let answer = me.call("messages.getForumTopics", &ask).await.map_err(|e| plainly(e, ""))?;
    let one = |t: &Value| {
        let mut out = icon(t);
        for (name, there) in [("message_thread_id", "id"), ("date", "date"), ("last_message_id", "top_message"), ("unread_count", "unread_count")] {
            out[name] = t[there].clone();
        }
        for (name, there) in [("is_closed", "closed"), ("is_hidden", "hidden"), ("is_pinned", "pinned")] {
            out[name] = (t[there] == true).into();
        }
        out
    };
    let all: Vec<Value> = answer["topics"].as_array().into_iter().flatten().filter(|t| t["_"] == "forumTopic").map(one).collect();
    Ok(json!({ "total_count": answer["count"], "topics": all }))
}
