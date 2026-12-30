// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::constants::methods::EMOJI_AT_ONCE;
use crate::methods::params::Params;
use crate::methods::set;
use crate::schema::encode::number;
use crate::shapes::file::sticker_in;
use serde_json::{json, Map, Value};
use std::rc::Rc;

pub async fn mine(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("messages.getAllStickers", &json!({ "hash": 0 })).await?;
    Ok(answer["sets"].as_array().into_iter().flatten().map(|set| Value::Object(about(set))).collect())
}

pub fn about(set: &Value) -> Map<String, Value> {
    let kind = if set["emojis"] == true { "custom_emoji" } else if set["masks"] == true { "mask" } else { "regular" };
    let mut out = Map::new();
    for (name, value) in [("name", set["short_name"].clone()), ("title", set["title"].clone()), ("sticker_type", kind.into()), ("sticker_count", set["count"].clone())] {
        out.insert(name.into(), value);
    }
    out
}

pub async fn keep(me: &Rc<Account>, params: &Params, add: bool) -> Result<Value, ApiError> {
    let name = params.needed("name")?;
    let set_of = json!({ "_": "inputStickerSetShortName", "short_name": name.rsplit('/').next() });
    match add {
        true => set(me, "messages.installStickerSet", json!({ "stickerset": set_of, "archived": false })).await,
        false => set(me, "messages.uninstallStickerSet", json!({ "stickerset": set_of })).await,
    }
}

async fn of(me: &Rc<Account>, set: Value) -> Result<Value, ApiError> {
    let answer = me.call("messages.getStickerSet", &json!({ "stickerset": set })).await?;
    let about = &answer["set"];
    let all: Vec<Value> = answer["documents"].as_array().into_iter().flatten().filter_map(|d| sticker_in(d, Some(about), me.id)).collect();
    let kind = if about["emojis"] == true { "custom_emoji" } else if about["masks"] == true { "mask" } else { "regular" };
    Ok(json!({ "name": about["short_name"], "title": about["title"], "sticker_type": kind, "stickers": all }))
}

pub async fn get(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("name").ok_or_else(|| ApiError::bad("name is empty"))?;
    let name = name.rsplit('/').next().unwrap_or("").to_string();
    of(me, json!({ "_": "inputStickerSetShortName", "short_name": name })).await
}

pub async fn topic_icons(me: &Rc<Account>) -> Result<Value, ApiError> {
    Ok(of(me, json!({ "_": "inputStickerSetEmojiDefaultTopicIcons" })).await?["stickers"].take())
}

pub async fn custom_emoji(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ids: Vec<i64> = params.whole("custom_emoji_ids")?.as_ref().and_then(Value::as_array).into_iter().flatten().filter_map(number).collect();
    if ids.is_empty() || ids.len() > EMOJI_AT_ONCE {
        return Err(ApiError::bad(format!("custom_emoji_ids must have 1 to {EMOJI_AT_ONCE} identifiers.")));
    }
    let answer = me.call("messages.getCustomEmojiDocuments", &json!({ "document_id": ids })).await?;
    Ok(answer.as_array().into_iter().flatten().filter_map(|d| sticker_in(d, None, me.id)).collect())
}
