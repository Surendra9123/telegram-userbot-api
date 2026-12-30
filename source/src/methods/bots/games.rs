// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::read_inline_id;
use crate::accounts::{Account, ApiError};
use crate::files::elsewhere;
use crate::methods::agreed;
use crate::methods::errors::plainly;
use crate::methods::messages::{edit, media};
use crate::methods::params::{person, target, Params};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn game(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let game = json!({ "_": "inputGameShortName", "bot_id": "me", "short_name": params.needed("game_short_name")? });
    media::sent(me, params, json!({ "media": { "_": "inputMediaGame", "id": game } }), "game").await
}

pub async fn score(me: &Rc<Account>, params: &Params, change: bool) -> Result<Value, ApiError> {
    let who = person(me, params, "user_id").await?;
    let mut ask = json!({ "user_id": who });
    if change {
        ask["score"] = params.int("score").ok_or_else(|| ApiError::bad("score is empty"))?.into();
        ask["edit_message"] = (!params.flag("disable_edit_message")).into();
        ask["force"] = params.flag("force").into();
    }
    if let Some(id) = params.text("inline_message_id") {
        let (dc, id) = read_inline_id(&id)?;
        ask["id"] = id;
        let answer = elsewhere(me, dc, if change { "messages.setInlineGameScore" } else { "messages.getInlineGameHighScores" }, &ask).await.map_err(|e| plainly(e, ""))?;
        return Ok(if change { agreed(answer) } else { scores(me, &answer) });
    }
    let (chat, id) = (target(me, params, "chat_id").await?, params.message_id()?);
    ask["peer"] = chat.into();
    ask["id"] = id.into();
    if !change {
        return Ok(scores(me, &me.call("messages.getGameHighScores", &ask).await.map_err(|e| plainly(e, ""))?));
    }
    let answer = me.call("messages.setGameScore", &ask).await.map_err(|e| match e.text.ends_with("SCORE_NOT_MODIFIED") || e.text.ends_with("BOT_SCORE_NOT_MODIFIED") {
        true => ApiError::bad("the score is not better than before; use force to set it anyway.").like(&e),
        false => plainly(e, ""),
    })?;
    edit::edited(me, chat, id, &answer).await
}

fn scores(me: &Account, answer: &Value) -> Value {
    let peers = me.peers.borrow();
    answer["scores"].as_array().into_iter().flatten().map(|s| json!({ "position": s["pos"], "user": peers.user(s["user_id"].as_i64().unwrap_or(0)), "score": s["score"] })).collect()
}
