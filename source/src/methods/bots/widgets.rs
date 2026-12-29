// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::read_inline_id;
use crate::accounts::{Account, ApiError};
use crate::files::elsewhere;
use crate::methods::errors::plainly;
use crate::methods::messages::media;
use crate::methods::messages::send::chat;
use crate::methods::params::{target, Params};
use serde_json::{json, Value};
use std::rc::Rc;

const DATA: [&str; 2] = ["public_data", "chat_data"];

pub fn input(params: &Params, name: &str) -> Result<Value, ApiError> {
    let mut out = if params.get("widget_id").is_some() {
        let id = params.int("widget_id").ok_or_else(|| ApiError::bad("widget_id is wrong"))?;
        json!({ "_": format!("{name}Id"), "widget_id": id })
    } else {
        let html = params.whole_text("html").ok_or_else(|| ApiError::bad("html is empty"))?;
        let size = |name: &str| params.int(name).unwrap_or(0).max(0);
        let mut out = json!({ "_": name, "html": html, "width": size("width"), "height": size("height") });
        if let Some(data) = params.whole_text("public_data") {
            out["public_data"] = data.into();
        }
        for (name, there) in [("allow_queries", "allow_queries"), ("is_shared", "shared_widget")] {
            if params.flag(name) {
                out[there] = true.into();
            }
        }
        out
    };
    if let Some(data) = params.whole_text("chat_data") {
        out["chat_data"] = data.into();
    }
    Ok(out)
}

pub async fn send(me: &Rc<Account>, params: &Params, shared: bool) -> Result<Value, ApiError> {
    if shared != params.get("widget_id").is_some() {
        return Err(ApiError::bad(if shared { "widget_id is empty" } else { "a shared widget is sent with sendSharedWidget" }));
    }
    me.find_chat(chat(me, params)?).await?;
    let mut ask = json!({ "media": input(params, "inputMediaWidget")? });
    media::caption(me, params, &mut ask)?;
    media::sent(me, params, ask, "widget").await
}

pub async fn answer(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "query_id": params.int("widget_query_id").ok_or_else(|| ApiError::bad("widget_query_id is empty"))? });
    if let Some(data) = params.whole_text("data") {
        ask["result"] = data.into();
    }
    me.call("messages.setBotWidgetQueryAnswer", &ask).await.map_err(|e| plainly(e, ""))
}

fn new_data(params: &Params, ask: &mut Value) {
    for name in DATA {
        if let Some(text) = params.all.get(name).and_then(Value::as_str) {
            ask[name] = text.into();
        }
    }
}

pub async fn edit(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    new_data(params, &mut ask);
    if let Some(id) = params.text("inline_message_id") {
        let (dc, id) = read_inline_id(&id)?;
        ask["id"] = id;
        return elsewhere(me, dc, "messages.editInlineBotMessageWidgetData", &ask).await.map_err(|e| plainly(e, "edit"));
    }
    ask["peer"] = target(me, params, "chat_id").await?.into();
    ask["id"] = params.message_id()?.into();
    me.call("messages.editMessageWidgetData", &ask).await.map_err(|e| plainly(e, "edit")).map(|_| true.into())
}

pub async fn edit_shared(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.int("widget_id").ok_or_else(|| ApiError::bad("widget_id is empty"))?;
    let mut ask = json!({ "widget_id": id, "public_data": params.whole_text("public_data").unwrap_or_default() });
    if let Some(time) = params.int("cache_time") {
        ask["cache_time"] = time.into();
    }
    me.call("messages.editWidgetData", &ask).await.map_err(|e| plainly(e, "edit"))
}
