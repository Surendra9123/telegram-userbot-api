// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::members::{permissions, rights_shown};
use super::settings_shown;
use crate::accounts::peers::{channel_id, chat_id_of, id_in, CHANNEL_BASE};
use crate::accounts::{Account, ApiError};
use crate::files::id::{FROM_PROFILE, FileId, Place};
use crate::methods::errors::plainly;
use crate::methods::messages::history::one_message;
use crate::methods::params::{person, target, Params};
use crate::shapes::{self, crypto, file};
use crate::text::from_telegram;
use serde_json::{json, Value};
use std::rc::Rc;

const MOST: i64 = 100;
const USER_FLAGS: [(&str, &str); 14] = [
    ("is_phone_calls_available", "phone_calls_available"),
    ("is_phone_calls_private", "phone_calls_private"),
    ("is_video_calls_available", "video_calls_available"),
    ("can_pin_message", "can_pin_message"),
    ("can_schedule_messages", "has_scheduled"),
    ("is_translations_disabled", "translations_disabled"),
    ("is_pinned_stories_available", "stories_pinned_available"),
    ("is_blocked_my_stories_from", "blocked_my_stories_from"),
    ("is_wallpaper_overridden", "wallpaper_overridden"),
    ("is_contact_require_premium", "contact_require_premium"),
    ("is_ads_enabled", "sponsored_enabled"),
    ("can_view_revenue", "can_view_revenue"),
    ("bot_can_manage_emoji_status", "bot_can_manage_emoji_status"),
    ("uses_unofficial_app", "unofficial_security_risk"),
];
const USER_MORE: [(&str, &str); 6] = [
    ("common_chat_count", "common_chats_count"),
    ("folder_id", "folder_id"),
    ("private_forward_name", "private_forward_name"),
    ("gift_count", "stargifts_count"),
    ("display_gifts_button", "display_gifts_button"),
    ("pending_rating_date", "stars_my_pending_rating_date"),
];
const CHAT_FLAGS: [(&str, &str); 21] = [
    ("can_view_participants", "can_view_participants"),
    ("can_set_username", "can_set_username"),
    ("can_set_location", "can_set_location"),
    ("can_set_sticker_set", "can_set_stickers"),
    ("can_schedule_messages", "has_scheduled"),
    ("can_view_stats", "can_view_stats"),
    ("can_view_revenue", "can_view_revenue"),
    ("can_view_stars_revenue", "can_view_stars_revenue"),
    ("can_delete_channel", "can_delete_channel"),
    ("can_send_paid_media", "paid_media_allowed"),
    ("can_send_gift", "stargifts_available"),
    ("is_blocked", "blocked"),
    ("is_translations_disabled", "translations_disabled"),
    ("is_pinned_stories_available", "stories_pinned_available"),
    ("is_ads_restricted", "restricted_sponsored"),
    ("is_paid_reactions_available", "paid_reactions_available"),
    ("is_paid_messages_available", "paid_messages_available"),
    ("view_forum_as_messages", "view_forum_as_messages"),
    ("has_aggressive_anti_spam_enabled", "antispam"),
    ("has_hidden_members", "participants_hidden"),
    ("has_welcome_messages", "has_welcome_messages"),
];
const CHAT_MORE: [(&str, &str); 18] = [
    ("administrator_count", "admins_count"),
    ("kicked_count", "kicked_count"),
    ("banned_count", "banned_count"),
    ("online_count", "online_count"),
    ("read_inbox_max_id", "read_inbox_max_id"),
    ("read_outbox_max_id", "read_outbox_max_id"),
    ("unread_count", "unread_count"),
    ("available_min_id", "available_min_id"),
    ("folder_id", "folder_id"),
    ("gift_count", "stargifts_count"),
    ("boosts_applied", "boosts_applied"),
    ("unrestrict_boost_count", "boosts_unrestrict"),
    ("slow_mode_delay", "slowmode_seconds"),
    ("slow_mode_next_send_date", "slowmode_next_send_date"),
    ("stats_dc_id", "stats_dc"),
    ("theme_name", "theme_emoticon"),
    ("pending_join_request_count", "requests_pending"),
    ("migrated_from_max_message_id", "migrated_from_max_id"),
];
fn rating(about: &Value) -> Value {
    let Some(level) = about["level"].as_i64() else { return Value::Null };
    let mut out = json!({ "level": level, "rating": about["stars"], "current_level_rating": about["current_level_stars"] });
    if about["next_level_stars"].is_i64() {
        out["next_level_rating"] = about["next_level_stars"].clone();
    }
    out
}

fn of_a_business(me: &Account, full: &Value, put: &mut impl FnMut(&str, Value)) {
    let (intro, place, hours) = (&full["business_intro"], &full["business_location"], &full["business_work_hours"]);
    if intro.is_object() {
        let mut out = json!({ "title": intro["title"], "message": intro["description"] });
        if let Some(sticker) = file::document(&intro["sticker"], "sticker", Place { account: me.id, ..Place::default() }) {
            out["sticker"] = sticker;
        }
        put("business_intro", out);
    }
    if place.is_object() {
        let mut out = json!({ "address": place["address"] });
        if place["geo_point"]["lat"].is_number() {
            out["location"] = json!({ "latitude": place["geo_point"]["lat"], "longitude": place["geo_point"]["long"] });
        }
        put("business_location", out);
    }
    if hours.is_object() {
        let open: Vec<Value> = hours["weekly_open"].as_array().into_iter().flatten().map(|o| json!({ "opening_minute": o["start_minute"], "closing_minute": o["end_minute"] })).collect();
        put("business_opening_hours", json!({ "time_zone_name": hours["timezone_id"], "opening_hours": open }));
    }
}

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

async fn short(me: &Rc<Account>, chat: i64) -> Result<Value, ApiError> {
    let (method, ask) = match channel_id(chat) {
        Some(_) => ("channels.getChannels", json!({ "id": [chat] })),
        None if chat < 0 => ("messages.getChats", json!({ "id": [-chat] })),
        None => ("users.getUsers", json!({ "id": [chat] })),
    };
    let answer = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    let all = if chat > 0 { &answer } else { &answer["chats"] };
    let whole = all.as_array().into_iter().flatten().find(|item| id_in(item) == Some(chat)).ok_or_else(|| ApiError::bad("chat not found"))?;
    let mut out = me.peers.borrow().chat(chat);
    looks(me, chat, whole, &mut out);
    Ok(out)
}

pub fn looks(me: &Account, chat: i64, whole: &Value, out: &mut Value) {
    let mut put = |name: &str, value: Value| {
        if !value.is_null() && value != false && value != "" {
            out[name] = value;
        }
    };
    let emoji = |value: &Value| Value::from(value.as_i64().map(|n| n.to_string()));
    put("accent_color_id", whole["color"]["color"].clone());
    put("background_custom_emoji_id", emoji(&whole["color"]["background_emoji_id"]));
    put("profile_accent_color_id", whole["profile_color"]["color"].clone());
    put("profile_background_custom_emoji_id", emoji(&whole["profile_color"]["background_emoji_id"]));
    put("emoji_status_custom_emoji_id", emoji(&whole["emoji_status"]["document_id"]));
    put("emoji_status_expiration_date", whole["emoji_status"]["until"].clone());
    put("photo", photo(me, chat, &whole["photo"]).into());
    let names = names(whole);
    if !names.is_empty() {
        put("active_usernames", names.into());
    }
    put("paid_message_star_count", whole["send_paid_messages_stars"].clone());
    put("is_stories_unavailable", (whole["stories_unavailable"] == true).into());
    put("community_id", whole["linked_community_id"].as_i64().map(|n| -CHANNEL_BASE - n).into());
    if chat < 0 {
        for (name, there) in [("member_count", "participants_count"), ("level", "level"), ("subscription_until_date", "subscription_until_date")] {
            put(name, whole[there].clone());
        }
        if whole["default_banned_rights"].is_object() || whole["broadcast"] != true {
            put("permissions", permissions(&whole["default_banned_rights"]).into());
        }
        if whole["admin_rights"].is_object() {
            put("administrator_rights", rights_shown(&whole["admin_rights"], whole["broadcast"] == true));
        }
    }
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
    if params.flag("is_short") {
        return short(me, chat).await;
    }
    let (full, whole) = full(me, chat).await?;
    let mut out = me.peers.borrow().chat(chat);
    looks(me, chat, &whole, &mut out);
    let mut put = |name: &str, value: Value| {
        if !value.is_null() && value != false && value != "" {
            out[name] = value;
        }
    };
    if whole["color"]["color"].is_null() {
        put("accent_color_id", (chat.unsigned_abs() as i64 % CHANNEL_BASE % 7).into());
    }
    put("accepted_gift_types", gifts(chat, &full));
    put("message_auto_delete_time", full["ttl_period"].clone());
    let (flags, more): (&[(&str, &str)], &[(&str, &str)]) = if chat > 0 { (&USER_FLAGS, &USER_MORE) } else { (&CHAT_FLAGS, &CHAT_MORE) };
    flags.iter().for_each(|(name, there)| put(name, (full[there] == true).into()));
    more.iter().for_each(|(name, there)| put(name, full[there].clone()));
    if chat > 0 {
        put("bio", full["about"].clone());
        put("has_private_forwards", full["private_forward_name"].is_string().into());
        put("has_private_read_dates", (full["read_dates_private"] == true).into());
        put("has_restricted_voice_and_video_messages", (full["voice_messages_forbidden"] == true).into());
        if full["birthday"].is_object() {
            let mut date = full["birthday"].clone();
            date.as_object_mut().map(|d| d.remove("_"));
            put("birthdate", date);
        }
        if let Some(channel) = full["personal_channel_id"].as_i64() {
            put("personal_chat", me.peers.borrow().chat(-CHANNEL_BASE - channel));
        }
        if full["wallet_card"].is_object() {
            put("ton_wallet_card", crypto::card(&full["wallet_card"]));
        }
        put("phone_number", whole["phone"].clone());
        put("is_contact", (whole["contact"] == true).into());
        put("is_blocked", (full["blocked"] == true).into());
        put("rating", rating(&full["stars_rating"]));
        put("pending_rating", rating(&full["stars_my_pending_rating"]));
        put("theme_name", full["theme"]["emoticon"].clone());
        put("settings", settings_shown(me, &full["settings"]));
        if let Some((text, entities)) = full["note"]["text"].as_str().map(|text| (text, from_telegram(&full["note"]["entities"], &me.peers.borrow()))) {
            put("note", text.into());
            put("note_entities", entities);
        }
        put("first_profile_audio", file::document(&full["saved_music"], "audio", Place { account: me.id, ..Place::default() }).into());
        of_a_business(me, &full, &mut put);
    } else {
        put("description", full["about"].clone());
        put("invite_link", full["exported_invite"]["link"].clone());
        let members = full["participants"]["participants"].as_array().map(|all| all.len() as i64);
        put("member_count", full["participants_count"].as_i64().or(whole["participants_count"].as_i64()).or(members).into());
        let reactions = &full["available_reactions"];
        match reactions["_"].as_str() {
            Some("chatReactionsSome") => put("available_reactions", reactions["reactions"].as_array().into_iter().flatten().map(shapes::reaction).collect()),
            Some("chatReactionsAll") => {}
            _ => put("available_reactions", json!([])),
        }
        put("migrate_from_chat_id", full["migrated_from_chat_id"].as_i64().map(|n| -n).into());
        put("send_as_chat", chat_id_of(&full["default_send_as"]).map(|id| me.peers.borrow().chat(id)).into());
        put("guard_bot", full["guard_bot_id"].as_i64().map(|id| me.peers.borrow().user(id)).into());
        put("linked_chat_id", full["linked_chat_id"].as_i64().map(|n| -CHANNEL_BASE - n).into());
        put("sticker_set_name", full["stickerset"]["short_name"].clone());
        put("custom_emoji_sticker_set_name", full["emojiset"]["short_name"].clone());
        if full["location"]["geo_point"].is_object() {
            let point = &full["location"]["geo_point"];
            put("location", json!({ "location": { "latitude": point["lat"], "longitude": point["long"] }, "address": full["location"]["address"] }));
        }
        let flags = [
            ("join_to_send_messages", whole["join_to_send"] == true),
            ("join_by_request", whole["join_request"] == true),
            ("has_visible_history", channel_id(chat).is_some() && whole["broadcast"] != true && full["hidden_prehistory"] != true),
        ];
        flags.into_iter().for_each(|(name, on)| put(name, on.into()));
    }
    put("max_reaction_count", full["reactions_limit"].as_i64().unwrap_or(11).into());
    if let Some(id) = full["pinned_msg_id"].as_i64().filter(|n| *n > 0) {
        put("pinned_message", one_message(me, chat, id).await.ok().flatten().into());
    }
    Ok(out)
}

pub async fn photos(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let user = person(me, params, "user_id").await?;
    let ask = json!({ "user_id": user, "offset": params.int("offset").unwrap_or(0).max(0), "max_id": 0, "limit": params.limit(MOST) });
    let answer = me.call("photos.getUserPhotos", &ask).await.map_err(|e| plainly(e, ""))?;
    let place = Place { account: me.id, chat: user, message: 0, from: FROM_PROFILE };
    let all: Vec<Value> = answer["photos"].as_array().into_iter().flatten().map(|p| file::photo(p, place)).filter(|p| p.as_array().is_some_and(|s| !s.is_empty())).collect();
    let total = answer["count"].as_i64().unwrap_or(ask["offset"].as_i64().unwrap_or(0) + all.len() as i64);
    Ok(json!({ "total_count": total, "photos": all }))
}

pub fn boost(me: &Account, about: &Value) -> Value {
    let is_giveaway = about["giveaway"] == true;
    let source = if is_giveaway { "giveaway" } else if about["gift"] == true { "gift_code" } else { "premium" };
    let mut out = json!({ "boost_id": about["id"], "add_date": about["date"], "expiration_date": about["expires"], "source": { "source": source } });
    if let Some(user) = about["user_id"].as_i64().filter(|_| about["unclaimed"] != true) {
        out["source"]["user"] = me.peers.borrow().user(user);
    }
    if is_giveaway {
        out["source"]["giveaway_message_id"] = about["giveaway_msg_id"].as_i64().unwrap_or(0).into();
        for (name, there) in [("prize_star_count", "stars"), ("is_unclaimed", "unclaimed")] {
            if !about[there].is_null() {
                out["source"][name] = about[there].clone();
            }
        }
    }
    out
}

pub async fn boosts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "user_id": person(me, params, "user_id").await? });
    let answer = me.call("premium.getUserBoosts", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(json!({ "boosts": answer["boosts"].as_array().into_iter().flatten().map(|b| boost(me, b)).collect::<Vec<_>>() }))
}
