// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::constants::methods::MEDIA_LIMIT;
use crate::files::is_old;
use crate::methods::chats::list::on;
use crate::methods::errors::{self, unchanged};
use crate::methods::messages::media;
use crate::methods::params::{target, Params};
use crate::methods::{agreed, set};
use crate::schema::encode::number;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn name(me: &Rc<Account>) -> Result<Value, ApiError> {
    me.call("users.getUsers", &json!({ "id": ["me"] })).await?;
    let user = me.peers.borrow().user(me.id);
    let parts: Vec<&str> = ["first_name", "last_name"].iter().filter_map(|n| user[*n].as_str()).filter(|n| !n.is_empty()).collect();
    Ok(json!({ "name": parts.join(" ") }))
}

pub async fn about(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("users.getFullUser", &json!({ "id": "me" })).await?;
    Ok(answer["full_user"]["about"].as_str().unwrap_or("").into())
}

pub async fn set_name(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    if let Some(first) = params.text("first_name").or(params.text("name")) {
        ask["first_name"] = first.into();
    }
    if let Some(last) = params.all.get("last_name").and_then(Value::as_str) {
        ask["last_name"] = last.into();
    }
    if ask.as_object().is_some_and(|a| a.is_empty()) {
        return Err(ApiError::bad("name is empty"));
    }
    me.call("account.updateProfile", &ask).await?;
    Ok(true.into())
}

pub async fn set_about(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let about = ["description", "short_description", "bio"].iter().find_map(|n| params.whole_text(n)).unwrap_or_default();
    me.call("account.updateProfile", &json!({ "about": about })).await?;
    Ok(true.into())
}

pub async fn set_username(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("username").unwrap_or_default();
    unchanged(me.call("account.updateUsername", &json!({ "username": name.trim_start_matches('@') })).await).map_err(errors::of_username)?;
    Ok(true.into())
}

pub async fn set_photo(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = match params.text("photo") {
        Some(text) if text.starts_with('{') => params.whole("photo")?,
        _ => params.get("photo").filter(|p| p.is_object()).cloned(),
    };
    let inner = given.map(|g| Params { all: g.as_object().cloned().unwrap_or_default(), files: params.files.clone() });
    let inner = inner.as_ref().unwrap_or(params);
    let mut ask = json!({ "fallback": params.flag("is_public") });
    if params.get("bot_user_id").is_some() {
        ask["bot"] = target(me, params, "bot_user_id").await?.into();
    }
    if ask["bot"].is_i64() && !media::has(inner, "photo") && !media::has(inner, "animation") {
        ask["id"] = json!({ "_": "inputPhotoEmpty" });
        me.call("photos.updateProfilePhoto", &ask).await.map_err(|e| errors::plainly(e, ""))?;
        return Ok(true.into());
    }
    let mut photo = media::picture(me, inner, "photo").await?;
    for name in ["id", "file", "video", "video_start_ts"] {
        if !photo[name].is_null() {
            ask[name] = photo[name].take();
        }
    }
    let method = if ask["id"].is_object() { "photos.updateProfilePhoto" } else { "photos.uploadProfilePhoto" };
    me.call_within(method, &ask, MEDIA_LIMIT).await.map_err(|e| errors::plainly(e, ""))?;
    Ok(true.into())
}

pub async fn add_audio(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut known = Vec::new();
    let id = media::kept(me, "audio", "audio", params, &json!("me"), &mut known).await?;
    let mut ask = json!({ "id": id });
    let mut answer = me.call("account.saveMusic", &ask).await;
    if answer.as_ref().is_err_and(|e| is_old(&e.text)) && !known.is_empty() {
        media::renewed(me, &mut ask, &known).await?;
        answer = me.call("account.saveMusic", &ask).await;
    }
    answer.map_err(|e| errors::plainly(e, "audio")).map(agreed)
}

pub async fn remove_photo(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "id": { "_": "inputPhotoEmpty" } });
    if params.get("bot_user_id").is_some() {
        ask["bot"] = target(me, params, "bot_user_id").await?.into();
    }
    if params.flag("is_public") {
        ask["fallback"] = true.into();
    }
    if me.is_bot || ask["bot"].is_i64() || ask["fallback"] == true {
        return set(me, "photos.updateProfilePhoto", ask).await;
    }
    let found = me.call("photos.getUserPhotos", &json!({ "user_id": "me", "offset": 0, "max_id": 0, "limit": 1 })).await?;
    if let Some(photo) = found["photos"].as_array().and_then(|p| p.first()).filter(|p| number(&p["access_hash"]).is_some()) {
        let id = json!({ "_": "inputPhoto", "id": photo["id"], "access_hash": photo["access_hash"], "file_reference": photo["file_reference"] });
        me.call("photos.deletePhotos", &json!({ "id": [id] })).await?;
    }
    Ok(true.into())
}

pub async fn emoji_status(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut status = match params.int("emoji_status_custom_emoji_id") {
        Some(id) => json!({ "_": "emojiStatus", "document_id": id }),
        None => json!({ "_": "emojiStatusEmpty" }),
    };
    if let Some(until) = params.int("emoji_status_expiration_date").filter(|n| *n > 0 && status["document_id"].is_i64()) {
        status["until"] = until.into();
    }
    set(me, "account.updateEmojiStatus", json!({ "emoji_status": status })).await
}

pub async fn color(me: &Rc<Account>, params: &Params, for_profile: bool) -> Result<Value, ApiError> {
    let mut color = json!({ "_": "peerColor" });
    for (name, there) in [("accent_color_id", "color"), ("background_custom_emoji_id", "background_emoji_id")] {
        if let Some(id) = params.int(name) {
            color[there] = id.into();
        }
    }
    if params.get("chat_id").is_some() {
        let mut ask = json!({ "for_profile": for_profile, "channel": target(me, params, "chat_id").await? });
        ["color", "background_emoji_id"].iter().filter(|n| color[**n].is_i64()).for_each(|n| ask[*n] = color[*n].clone());
        return set(me, "channels.updateColor", ask).await;
    }
    if let Some(id) = params.int("collectible_id") {
        color = json!({ "_": "inputPeerColorCollectible", "collectible_id": id });
    }
    set(me, "account.updateColor", json!({ "for_profile": for_profile, "color": color })).await
}

pub async fn birthday(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    if let (Some(day), Some(month)) = (params.int("day"), params.int("month")) {
        ask["birthday"] = json!({ "_": "birthday", "day": day, "month": month });
        if let Some(year) = params.int("year") {
            ask["birthday"]["year"] = year.into();
        }
    } else if ["day", "month", "year"].iter().any(|name| params.get(name).is_some()) {
        return Err(ApiError::bad("day and month are both needed."));
    }
    set(me, "account.updateBirthday", ask).await
}

pub async fn personal_channel(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let channel = if params.get("chat_id").is_some() { target(me, params, "chat_id").await?.into() } else { json!({ "_": "inputChannelEmpty" }) };
    set(me, "account.updatePersonalChannel", json!({ "channel": channel })).await
}

pub async fn online(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    me.call("account.updateStatus", &json!({ "offline": !on(params, "online") })).await.map_err(|e| errors::plainly(e, ""))?;
    Ok(true.into())
}
