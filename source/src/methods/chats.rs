// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::members::permissions;
use super::send::{plainly, unchanged};
use super::{describe, media, one_message, person, target, Params};
use crate::accounts::peers::{channel_id, id_in, CHANNEL_BASE};
use crate::accounts::{Account, ApiError};
use crate::files::id::{FileId, Place, FROM_EMOJI, FROM_PROFILE, FROM_SET};
use crate::schema::encode::number;
use serde_json::{json, Value};
use std::rc::Rc;

const MOST: i64 = 100;
const MOST_EMOJI: usize = 200;
const LIMIT: f64 = 60.0;

pub async fn full(me: &Rc<Account>, chat: i64) -> Result<(Value, Value), ApiError> {
    let (mut answer, name, list) = match channel_id(chat) {
        Some(_) => (me.call("channels.getFullChannel", &json!({ "channel": chat })).await, "full_chat", "chats"),
        None if chat < 0 => (me.call("messages.getFullChat", &json!({ "chat_id": -chat })).await, "full_chat", "chats"),
        None => (me.call("users.getFullUser", &json!({ "id": chat })).await, "full_user", "users"),
    };
    if let Err(e) = answer {
        answer = Err(plainly(e, ""));
    }
    let mut answer = answer?;
    let mut whole = Value::Null;
    if let Value::Array(all) = answer[list].take() {
        whole = all.into_iter().find(|item| id_in(item) == Some(chat)).unwrap_or(Value::Null);
    }
    Ok((answer[name].take(), whole))
}

fn photo(me: &Account, chat: i64, about: &Value) -> Option<Value> {
    let hash = me.peers.borrow().hash(chat).unwrap_or(0);
    let place = Place { account: me.id, chat, ..Place::default() };
    let file = |big: bool| FileId::of_chat(about, big, hash, place);
    let (small, big) = (file(false)?, file(true)?);
    Some(json!({ "small_file_id": small.text(), "small_file_unique_id": small.unique(), "big_file_id": big.text(), "big_file_unique_id": big.unique() }))
}

fn names(whole: &Value) -> Vec<Value> {
    let more = whole["usernames"].as_array().into_iter().flatten().filter(|u| u["active"] == true).map(|u| u["username"].clone());
    let first = Some(whole["username"].clone()).filter(Value::is_string);
    let mut out: Vec<Value> = first.into_iter().collect();
    more.for_each(|n| if !out.contains(&n) { out.push(n) });
    out
}

fn gifts(chat: i64, full: &Value) -> Value {
    let takes = |name: &str| if chat > 0 { full["disallowed_gifts"][format!("disallow_{name}")] != true } else { full["stargifts_available"] == true };
    json!({
        "unlimited_gifts": takes("unlimited_stargifts"),
        "limited_gifts": takes("limited_stargifts"),
        "unique_gifts": takes("unique_stargifts"),
        "premium_subscription": takes("premium_gifts"),
        "gifts_from_channels": takes("stargifts_from_channels"),
    })
}

pub async fn get(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let (full, whole) = full(me, chat).await?;
    let mut out = me.peers.borrow().chat(chat);
    let mut put = |name: &str, value: Value| {
        if !value.is_null() && value != false && value != "" {
            out[name] = value;
        }
    };
    let color = whole["color"]["color"].as_i64().unwrap_or(chat.unsigned_abs() as i64 % CHANNEL_BASE % 7);
    put("accent_color_id", color.into());
    put("accepted_gift_types", gifts(chat, &full));
    put("background_custom_emoji_id", whole["color"]["background_emoji_id"].as_i64().map(|n| n.to_string()).into());
    put("profile_accent_color_id", whole["profile_color"]["color"].clone());
    put("profile_background_custom_emoji_id", whole["profile_color"]["background_emoji_id"].as_i64().map(|n| n.to_string()).into());
    put("emoji_status_custom_emoji_id", whole["emoji_status"]["document_id"].as_i64().map(|n| n.to_string()).into());
    put("emoji_status_expiration_date", whole["emoji_status"]["until"].clone());
    put("photo", photo(me, chat, &whole["photo"]).into());
    let names = names(&whole);
    if !names.is_empty() {
        put("active_usernames", names.into());
    }
    put("message_auto_delete_time", full["ttl_period"].clone());
    put("paid_message_star_count", whole["send_paid_messages_stars"].clone());
    if chat > 0 {
        put("bio", full["about"].clone());
        put("has_private_forwards", full["private_forward_name"].is_string().into());
        put("has_restricted_voice_and_video_messages", (full["voice_messages_forbidden"] == true).into());
        if full["birthday"].is_object() {
            let mut date = full["birthday"].clone();
            date.as_object_mut().map(|d| d.remove("_"));
            put("birthdate", date);
        }
        if let Some(channel) = full["personal_channel_id"].as_i64() {
            put("personal_chat", me.peers.borrow().chat(-CHANNEL_BASE - channel));
        }
        put("phone_number", whole["phone"].clone());
        put("is_contact", (whole["contact"] == true).into());
        put("is_blocked", (full["blocked"] == true).into());
        put("common_chat_count", full["common_chats_count"].clone());
    } else {
        put("description", full["about"].clone());
        put("invite_link", full["exported_invite"]["link"].clone());
        put("member_count", full["participants_count"].as_i64().or(whole["participants_count"].as_i64()).into());
        put("online_count", full["online_count"].clone());
        if whole["default_banned_rights"].is_object() || whole["broadcast"] != true {
            put("permissions", permissions(&whole["default_banned_rights"]).into());
        }
        let reactions = &full["available_reactions"];
        match reactions["_"].as_str() {
            Some("chatReactionsSome") => put("available_reactions", reactions["reactions"].as_array().into_iter().flatten().map(describe::reaction).collect()),
            Some("chatReactionsAll") => {}
            _ => put("available_reactions", json!([])),
        }
        put("slow_mode_delay", full["slowmode_seconds"].clone());
        put("unrestrict_boost_count", full["boosts_unrestrict"].clone());
        put("linked_chat_id", full["linked_chat_id"].as_i64().map(|n| -CHANNEL_BASE - n).into());
        put("sticker_set_name", full["stickerset"]["short_name"].clone());
        put("custom_emoji_sticker_set_name", full["emojiset"]["short_name"].clone());
        put("pending_join_request_count", full["requests_pending"].clone());
        if full["location"]["geo_point"].is_object() {
            let point = &full["location"]["geo_point"];
            put("location", json!({ "location": { "latitude": point["lat"], "longitude": point["long"] }, "address": full["location"]["address"] }));
        }
        let flags = [
            ("join_to_send_messages", whole["join_to_send"] == true),
            ("join_by_request", whole["join_request"] == true),
            ("has_protected_content", whole["noforwards"] == true),
            ("has_hidden_members", full["participants_hidden"] == true),
            ("has_aggressive_anti_spam_enabled", full["antispam"] == true),
            ("has_visible_history", channel_id(chat).is_some() && whole["broadcast"] != true && full["hidden_prehistory"] != true),
            ("can_set_sticker_set", full["can_set_stickers"] == true),
            ("can_send_paid_media", full["paid_media_allowed"] == true),
        ];
        flags.into_iter().for_each(|(name, on)| put(name, on.into()));
    }
    put("max_reaction_count", full["reactions_limit"].as_i64().unwrap_or(11).into());
    if let Some(id) = full["pinned_msg_id"].as_i64().filter(|n| *n > 0) {
        put("pinned_message", one_message(me, chat, id).await.ok().flatten().into());
    }
    Ok(out)
}

pub async fn leave(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.leaveChannel", &json!({ "channel": chat })).await,
        None if chat < 0 => me.call("messages.deleteChatUser", &json!({ "chat_id": -chat, "user_id": "me" })).await,
        None => return Err(ApiError::bad("a private chat cannot be left")),
    };
    match answer {
        Err(e) if !e.text.ends_with("USER_NOT_PARTICIPANT") => Err(plainly(e, "")),
        _ => Ok(true.into()),
    }
}

fn no_private(chat: i64, what: &str) -> Result<(), ApiError> {
    if chat > 0 { Err(ApiError::bad(format!("can't change private chat {what}"))) } else { Ok(()) }
}

pub async fn set_title(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "title")?;
    let title = params.text("title").ok_or_else(|| ApiError::bad("title must be non-empty"))?;
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.editTitle", &json!({ "channel": chat, "title": title })).await,
        None => me.call("messages.editChatTitle", &json!({ "chat_id": -chat, "title": title })).await,
    };
    unchanged(answer).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn set_description(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "description")?;
    me.call("messages.editChatAbout", &json!({ "peer": chat, "about": params.whole_text("description").unwrap_or_default() })).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn set_photo(me: &Rc<Account>, params: &Params, remove: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    no_private(chat, "photo")?;
    let photo = if remove { json!({ "_": "inputChatPhotoEmpty" }) } else { media::picture(me, params, "photo").await? };
    let answer = match channel_id(chat) {
        Some(_) => me.call_within("channels.editPhoto", &json!({ "channel": chat, "photo": photo }), LIMIT).await,
        None => me.call_within("messages.editChatPhoto", &json!({ "chat_id": -chat, "photo": photo }), LIMIT).await,
    };
    unchanged(answer).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn set_stickers(me: &Rc<Account>, params: &Params, remove: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if channel_id(chat).is_none() {
        return Err(ApiError::bad("method is available only in supergroups"));
    }
    let set = match remove {
        true => json!({ "_": "inputStickerSetEmpty" }),
        false => json!({ "_": "inputStickerSetShortName", "short_name": params.text("sticker_set_name").ok_or_else(|| ApiError::bad("sticker_set_name is empty"))? }),
    };
    unchanged(me.call("channels.setStickers", &json!({ "channel": chat, "stickerset": set })).await).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn photos(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let user = person(me, params, "user_id").await?;
    let ask = json!({ "user_id": user, "offset": params.int("offset").unwrap_or(0).max(0), "max_id": 0, "limit": params.int("limit").unwrap_or(MOST).clamp(1, MOST) });
    let answer = me.call("photos.getUserPhotos", &ask).await.map_err(|e| plainly(e, ""))?;
    let place = Place { account: me.id, chat: user, message: 0, from: FROM_PROFILE };
    let all: Vec<Value> = answer["photos"].as_array().into_iter().flatten().map(|p| describe::photo(p, place)).filter(|p| p.as_array().is_some_and(|s| !s.is_empty())).collect();
    let total = answer["count"].as_i64().unwrap_or(ask["offset"].as_i64().unwrap_or(0) + all.len() as i64);
    Ok(json!({ "total_count": total, "photos": all }))
}

pub async fn boosts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "user_id": person(me, params, "user_id").await? });
    let answer = me.call("premium.getUserBoosts", &ask).await.map_err(|e| plainly(e, ""))?;
    let one = |b: &Value| {
        let source = if b["giveaway"] == true { "giveaway" } else if b["gift"] == true { "gift_code" } else { "premium" };
        let mut out = json!({ "boost_id": b["id"], "add_date": b["date"], "expiration_date": b["expires"], "source": { "source": source } });
        if let Some(user) = b["user_id"].as_i64() {
            out["source"]["user"] = me.peers.borrow().user(user);
        }
        out
    };
    Ok(json!({ "boosts": answer["boosts"].as_array().into_iter().flatten().map(one).collect::<Vec<_>>() }))
}

fn sticker(document: &Value, set: Option<&Value>, me: &Account) -> Option<Value> {
    let number = |name: &str| set.and_then(|s| s[name].as_i64()).unwrap_or(0);
    let place = Place { account: me.id, chat: number("id"), message: number("access_hash"), from: if set.is_some() { FROM_SET } else { FROM_EMOJI } };
    let mut out = describe::document(document, "sticker", place)?;
    if let Some(name) = set.map(|s| s["short_name"].clone()).filter(Value::is_string) {
        out["set_name"] = name;
    }
    Some(out)
}

async fn stickers(me: &Rc<Account>, set: Value) -> Result<Value, ApiError> {
    let answer = me.call("messages.getStickerSet", &json!({ "stickerset": set })).await?;
    let about = &answer["set"];
    let all: Vec<Value> = answer["documents"].as_array().into_iter().flatten().filter_map(|d| sticker(d, Some(about), me)).collect();
    let kind = if about["emojis"] == true { "custom_emoji" } else if about["masks"] == true { "mask" } else { "regular" };
    Ok(json!({ "name": about["short_name"], "title": about["title"], "sticker_type": kind, "stickers": all }))
}

pub async fn sticker_set(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let name = params.text("name").ok_or_else(|| ApiError::bad("name is empty"))?;
    let name = name.rsplit('/').next().unwrap_or("").to_string();
    stickers(me, json!({ "_": "inputStickerSetShortName", "short_name": name })).await
}

pub async fn topic_icons(me: &Rc<Account>) -> Result<Value, ApiError> {
    Ok(stickers(me, json!({ "_": "inputStickerSetEmojiDefaultTopicIcons" })).await?["stickers"].take())
}

pub async fn custom_emoji(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ids: Vec<i64> = params.whole("custom_emoji_ids")?.as_ref().and_then(Value::as_array).into_iter().flatten().filter_map(number).collect();
    if ids.is_empty() || ids.len() > MOST_EMOJI {
        return Err(ApiError::bad(format!("custom_emoji_ids must have 1 to {MOST_EMOJI} identifiers")));
    }
    let answer = me.call("messages.getCustomEmojiDocuments", &json!({ "document_id": ids })).await?;
    Ok(answer.as_array().into_iter().flatten().filter_map(|d| sticker(d, None, me)).collect())
}
