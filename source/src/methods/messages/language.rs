// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::formatted;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{TRANSCRIPT_PAUSE, TRANSCRIPT_TRIES};
use crate::engine::pause;
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use crate::text::{self, from_telegram};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn translate(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "to_lang": params.text("to_language_code").ok_or_else(|| ApiError::bad("to_language_code is empty"))? });
    if let Some(tone) = params.text("tone") {
        ask["tone"] = tone.into();
    }
    let many = params.get("message_ids").is_some();
    if let Some(words) = params.whole_text("text") {
        let entities = params.whole("entities")?.unwrap_or(Value::Null);
        let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
        ask["text"] = json!([{ "_": "textWithEntities", "text": words, "entities": text::to_telegram(&spans, &me.peers.borrow()) }]);
    } else {
        ask["peer"] = target(me, params, "chat_id").await?.into();
        ask["id"] = if many { params.ids("message_ids")? } else { vec![params.message_id()?] }.into();
    }
    let answer = me.call("messages.translateText", &ask).await.map_err(|e| plainly(e, "translate"))?;
    let peers = me.peers.borrow();
    let one = |t: &Value| {
        let mut out = json!({ "text": t["text"] });
        if t["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out["entities"] = from_telegram(&t["entities"], &peers);
        }
        out
    };
    let mut all: Vec<Value> = answer["result"].as_array().into_iter().flatten().map(one).collect();
    if many { Ok(all.into()) } else { all.pop().ok_or_else(|| ApiError::bad("there is no text to translate.")) }
}

pub async fn transcribe(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()? });
    let mut tries = 0;
    loop {
        let answer = me.call("messages.transcribeAudio", &ask).await.map_err(|e| match e.text.rsplit(": ").next() {
            Some("PREMIUM_ACCOUNT_REQUIRED") => ApiError::bad("only accounts with Telegram Premium can use this method."),
            Some("TRANSCRIPTION_FAILED") => ApiError::bad("Telegram cannot understand the recording."),
            _ => plainly(e, ""),
        })?;
        tries += 1;
        if answer["pending"] != true || tries >= TRANSCRIPT_TRIES {
            return Ok(json!({ "text": answer["text"], "is_final": answer["pending"] != true }));
        }
        pause(TRANSCRIPT_PAUSE).await;
    }
}
