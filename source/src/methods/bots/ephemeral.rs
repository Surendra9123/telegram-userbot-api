// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::methods::errors::{plainly, unchanged};
use crate::methods::messages::send::words;
use crate::methods::messages::{markup, media, rich};
use crate::methods::params::{person, target, Params};
use crate::methods::set;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn ephemeral(me: &Rc<Account>, params: &Params, what: &str) -> Result<Value, ApiError> {
    let id = params.int("ephemeral_message_id").ok_or_else(|| ApiError::bad("ephemeral_message_id is empty"))?;
    let mut ask = json!({ "receiver_id": person(me, params, "receiver_user_id").await?, "id": id });
    if params.get("chat_id").is_some() {
        ask["peer"] = target(me, params, "chat_id").await?.into();
    }
    if what == "delete" {
        return set(me, "ephemeral.deleteMessage", ask).await;
    }
    markup::put(me, params, &mut ask)?;
    match what {
        "text" if params.get("rich_message").is_some() => ask["rich_message"] = rich::in_params(me, params, &json!("me")).await?.0,
        "text" => words(me, params, &mut ask)?,
        "caption" => media::caption(me, params, &mut ask)?,
        "media" => {
            let Some(Value::Object(item)) = params.whole("media")? else { return Err(ApiError::bad("media must be an object.")) };
            let item = Params { all: item, files: params.files.clone() };
            let kind = item.text("type").unwrap_or_default();
            let mut known = Vec::new();
            let file = media::kept(me, &kind, "media", &item, &json!("me"), &mut known).await?;
            ask["media"] = json!({ "_": if kind == "photo" { "inputMediaPhoto" } else { "inputMediaDocument" }, "id": file });
            media::caption(me, &item, &mut ask)?;
        }
        _ => {}
    }
    unchanged(me.call("ephemeral.editMessage", &ask).await).map(|_| true.into()).map_err(|e| plainly(e, "edit"))
}
