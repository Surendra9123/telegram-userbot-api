// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::constants::formats::STICKER_FORMATS;
use crate::constants::methods::{STICKERS_IN_A_NEW_SET, UPLOAD_LIMIT};
use crate::files::id::{FileId, Place};
use crate::files::source::Source;
use crate::files::upload::upload;
use crate::files::{is_old, reference};
use crate::methods::errors::plainly;
use crate::methods::messages::media;
use crate::methods::params::{person, Params};
use crate::methods::set;
use crate::methods::table::{last_part, mask};
use crate::shapes::file;
use serde_json::{json, Value};
use std::rc::Rc;

async fn stored(me: &Rc<Account>, params: &Params, field: &str, format: &str, user: &Value) -> Result<Value, ApiError> {
    let usual = STICKER_FORMATS.iter().find(|f| f.0 == format).ok_or_else(|| ApiError::bad("the format of a sticker must be static, animated or video."))?.1;
    let Some(Source::New(given)) = media::source(me, params, field).await? else { return Err(ApiError::bad(format!("{field} must be a new file."))) };
    let found = given.mime();
    let mime = if format == "static" && found == "image/png" { found } else { usual.to_string() };
    let name = if given.name.trim().is_empty() { format!("sticker.{}", mime.rsplit(['/', '-']).next().unwrap_or("webp").replace("tgsticker", "tgs")) } else { given.name.clone() };
    let mut attributes = vec![json!({ "_": "documentAttributeFilename", "file_name": name })];
    if mime != "image/png" {
        attributes.insert(0, json!({ "_": "documentAttributeSticker", "alt": "", "stickerset": { "_": "inputStickerSetEmpty" } }));
    }
    let file = json!({ "_": "inputMediaUploadedDocument", "file": upload(me, &given, params.watch()).await?, "mime_type": mime, "attributes": attributes });
    let mut answer = me.call_within("messages.uploadMedia", &json!({ "peer": user, "media": file }), UPLOAD_LIMIT).await.map_err(|e| plainly(e, ""))?;
    let document = answer["document"].take();
    if document["id"].is_i64() { Ok(document) } else { Err(ApiError::new(500, "Internal Server Error: Telegram did not keep the file.")) }
}

fn input(document: &Value) -> Value {
    json!({ "_": "inputDocument", "id": document["id"], "access_hash": document["access_hash"], "file_reference": document["file_reference"] })
}

async fn whose(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    Ok(if params.get("user_id").is_some() { person(me, params, "user_id").await?.into() } else { "me".into() })
}

async fn item(me: &Rc<Account>, params: &Params, given: Value, user: &Value, known: &mut Vec<FileId>) -> Result<Value, ApiError> {
    let Value::Object(all) = given else { return Err(ApiError::bad("a sticker must be an object.")) };
    let given = Params { all, files: params.files.clone() };
    let emoji: String = given.whole("emoji_list")?.as_ref().and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    if emoji.is_empty() {
        return Err(ApiError::bad("emoji_list of a sticker is empty."));
    }
    let document = match media::source(me, &given, "sticker").await? {
        Some(Source::Known(file)) => {
            let input = file.input(&reference(me, &file));
            known.push(*file);
            input
        }
        Some(_) => input(&stored(me, &given, "sticker", &given.text("format").unwrap_or_else(|| "static".into()), user).await?),
        None => return Err(ApiError::bad("there is no sticker in the request")),
    };
    let mut out = json!({ "_": "inputStickerSetItem", "document": document, "emoji": emoji });
    if let Some(place) = given.whole("mask_position")? {
        out["mask_coords"] = mask(&place)?;
    }
    let words: Vec<String> = given.whole("keywords")?.as_ref().and_then(Value::as_array).into_iter().flatten().filter_map(|w| w.as_str().map(str::to_string)).collect();
    if !words.is_empty() {
        out["keywords"] = words.join(",").into();
    }
    Ok(out)
}

async fn say(me: &Rc<Account>, method: &str, mut ask: Value, known: &[FileId]) -> Result<Value, ApiError> {
    let mut answer = me.call_within(method, &ask, UPLOAD_LIMIT).await;
    if !known.is_empty() && answer.as_ref().is_err_and(|e| is_old(&e.text)) {
        media::renewed(me, &mut ask, known).await?;
        answer = me.call_within(method, &ask, UPLOAD_LIMIT).await;
    }
    answer.map(|_| true.into()).map_err(|e| plainly(e, ""))
}

fn set_of(params: &Params) -> Result<Value, ApiError> {
    Ok(json!({ "_": "inputStickerSetShortName", "short_name": last_part(&params.needed("name")?) }))
}

pub async fn upload_file(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let format = params.text("sticker_format").unwrap_or_else(|| "static".into());
    let document = stored(me, params, "sticker", &format, &whose(me, params).await?).await?;
    let kind = if document["mime_type"] == "image/png" { "document" } else { "sticker" };
    let about = file::document(&document, kind, Place { account: me.id, ..Place::default() }).unwrap_or_default();
    Ok(json!({ "file_id": about["file_id"], "file_unique_id": about["file_unique_id"], "file_size": about["file_size"] }))
}

pub async fn create(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let user = whose(me, params).await?;
    let Some(Value::Array(given)) = params.whole("stickers")? else { return Err(ApiError::bad("stickers must be a list.")) };
    if given.is_empty() || given.len() > STICKERS_IN_A_NEW_SET {
        return Err(ApiError::bad(format!("1 to {STICKERS_IN_A_NEW_SET} stickers are needed.")));
    }
    let (mut known, mut all) = (Vec::new(), Vec::with_capacity(given.len()));
    for one in given {
        all.push(item(me, params, one, &user, &mut known).await?);
    }
    let kind = params.text("sticker_type").unwrap_or_else(|| "regular".into());
    let ask = json!({
        "user_id": user, "title": params.needed("title")?, "short_name": params.needed("name")?, "stickers": all,
        "masks": kind == "mask", "emojis": kind == "custom_emoji", "text_color": params.flag("needs_repainting"),
    });
    say(me, "stickers.createStickerSet", ask, &known).await
}

pub async fn add(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut known = Vec::new();
    let one = item(me, params, params.whole("sticker")?.unwrap_or(Value::Null), &whose(me, params).await?, &mut known).await?;
    say(me, "stickers.addStickerToSet", json!({ "stickerset": set_of(params)?, "sticker": one }), &known).await
}

pub async fn replace(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let old = media::file_id(me, &params.needed("old_sticker")?)?;
    let input = old.input(&reference(me, &old));
    let mut known = vec![old];
    let one = item(me, params, params.whole("sticker")?.unwrap_or(Value::Null), &whose(me, params).await?, &mut known).await?;
    say(me, "stickers.replaceSticker", json!({ "sticker": input, "new_sticker": one }), &known).await
}

pub async fn thumbnail(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut known = Vec::new();
    let thumb = match media::source(me, params, "thumbnail").await? {
        None => json!({ "_": "inputDocumentEmpty" }),
        Some(Source::Known(file)) => {
            let input = file.input(&reference(me, &file));
            known.push(*file);
            input
        }
        Some(_) => input(&stored(me, params, "thumbnail", &params.text("format").unwrap_or_else(|| "static".into()), &whose(me, params).await?).await?),
    };
    say(me, "stickers.setStickerSetThumb", json!({ "stickerset": set_of(params)?, "thumb": thumb }), &known).await
}

pub async fn order(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let kind = params.text("sticker_type").unwrap_or_default();
    set(me, "messages.reorderStickerSets", json!({ "masks": kind == "mask", "emojis": kind == "custom_emoji", "order": params.ids("sticker_set_ids")? })).await
}
