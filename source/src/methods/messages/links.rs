// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::history::one_message;
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::formats::LINK_STARTS;
use crate::constants::telegram::CHANNEL_BASE;
use crate::methods::errors::plainly;
use crate::methods::params::{target, target_of, Params};
use serde_json::{json, Value};
use std::rc::Rc;

fn parts_of(link: &str) -> Option<(Value, i64, Option<i64>)> {
    let (path, query) = link.trim().split_once('?').unwrap_or((link.trim(), ""));
    let asked = |name: &str| query.split('&').find_map(|part| part.strip_prefix(name)?.strip_prefix('='));
    let number = |text: &str| text.parse::<i64>().ok().filter(|n| *n > 0);
    let channel = |text: &str| number(text).map(|n| Value::from(-CHANNEL_BASE - n));
    let comment = asked("comment").and_then(number);
    if let Some(kind) = path.strip_prefix("tg://") {
        let chat = match kind.trim_matches('/') {
            "resolve" => asked("domain")?.into(),
            "privatepost" => channel(asked("channel")?)?,
            _ => return None,
        };
        return Some((chat, number(asked("post")?)?, comment));
    }
    let path = path.strip_prefix("https://").or_else(|| path.strip_prefix("http://")).unwrap_or(path);
    let path = LINK_STARTS.iter().find_map(|start| path.strip_prefix(start))?;
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let (chat, rest) = match parts[..] {
        ["c", id, ref rest @ ..] => (channel(id)?, rest),
        ["s", name, ref rest @ ..] | [name, ref rest @ ..] => (name.into(), rest),
        _ => return None,
    };
    match rest {
        [id] | [_, id] => Some((chat, number(id)?, comment)),
        _ => None,
    }
}

async fn discussed(me: &Rc<Account>, chat: i64, id: i64) -> Result<Value, ApiError> {
    let mut found = me.call("messages.getDiscussionMessage", &json!({ "peer": chat, "msg_id": id })).await.map_err(|e| plainly(e, ""))?;
    match found["messages"].as_array_mut().and_then(Vec::pop) {
        Some(message) => Ok(message),
        None => Err(ApiError::bad("this message has no comments.")),
    }
}

pub async fn by_link(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let link = params.text("link").ok_or_else(|| ApiError::bad("link is empty"))?;
    let (chat, id, comment) = parts_of(&link).ok_or_else(|| ApiError::bad("this is not a link to a message."))?;
    let mut place = (target_of(me, &chat).await?, id);
    if let Some(comment) = comment {
        let there = discussed(me, place.0, place.1).await?;
        place = (chat_id_of(&there["peer_id"]).unwrap_or(place.0), comment);
    }
    one_message(me, place.0, place.1).await?.ok_or_else(|| ApiError::bad("message not found"))
}

pub async fn link(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if chat > -CHANNEL_BASE {
        return Err(ApiError::bad("only messages in channels and supergroups have a link."));
    }
    let ask = json!({ "channel": chat, "id": params.message_id()?, "thread": params.flag("in_thread") });
    let mut answer = me.call("channels.exportMessageLink", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(answer["link"].take())
}

pub async fn discussion(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let found = discussed(me, chat, params.message_id()?).await?;
    me.message(&found).ok_or_else(|| ApiError::bad("message not found"))
}
