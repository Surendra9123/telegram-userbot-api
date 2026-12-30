// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::constants::methods::PAGE;
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn list(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = match params.get("message_ids").or(params.get("message_id")) {
        Some(_) => me.call("messages.getScheduledMessages", &json!({ "peer": chat, "id": ids(params)? })).await,
        None => me.call("messages.getScheduledHistory", &json!({ "peer": chat })).await,
    };
    let answer = answer.map_err(|e| plainly(e, ""))?;
    Ok(answer["messages"].as_array().into_iter().flatten().filter_map(|m| me.scheduled(m)).collect())
}

fn ids(params: &Params) -> Result<Vec<i64>, ApiError> {
    let ids = if params.get("message_ids").is_some() { params.ids("message_ids")? } else { vec![params.message_id()?] };
    if ids.is_empty() || ids.len() > PAGE as usize { Err(ApiError::bad(format!("1 to {PAGE} message identifiers are needed."))) } else { Ok(ids) }
}

pub async fn send(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "id": ids(params)? });
    let answer = me.call("messages.sendScheduledMessages", &ask).await.map_err(|e| plainly(e, "send"))?;
    let new = answer["updates"].as_array().into_iter().flatten().filter(|u| u["_"] == "updateNewMessage" || u["_"] == "updateNewChannelMessage");
    Ok(new.filter_map(|u| me.message(&u["message"])).collect())
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "id": ids(params)? });
    me.call("messages.deleteScheduledMessages", &ask).await.map_err(|e| plainly(e, "delete"))?;
    Ok(true.into())
}
