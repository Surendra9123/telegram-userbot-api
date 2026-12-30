// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::crypto;
use crate::constants::methods::BIGGEST_WIDGET_DATA;
use crate::constants::names::WIDGET_DATA;
use crate::constants::telegram::CHANNEL_BASE;
use crate::methods::bots::commands::text_in;
use crate::methods::bots::inline::inline_id;
use crate::schema::encode::from_base64;
use serde_json::{json, Value};
use std::io::Read;

fn order(info: &Value) -> Value {
    let mut out = json!({});
    for (name, there) in [("name", "name"), ("phone_number", "phone"), ("email", "email")] {
        if info[there].is_string() {
            out[name] = info[there].clone();
        }
    }
    if info["shipping_address"].is_object() {
        out["shipping_address"] = address(&info["shipping_address"]);
    }
    out
}

fn address(there: &Value) -> Value {
    json!({
        "country_code": there["country_iso2"], "state": there["state"], "city": there["city"],
        "street_line1": there["street_line1"], "street_line2": there["street_line2"], "post_code": there["post_code"],
    })
}

pub fn payment(about: &Value) -> Value {
    let mut out = json!({ "currency": about["currency"], "total_amount": about["total_amount"] });
    if about["payload"].is_string() {
        out["invoice_payload"] = text_in(&about["payload"]).into();
    }
    if about["charge"].is_object() {
        out["telegram_payment_charge_id"] = about["charge"]["id"].clone();
        out["provider_payment_charge_id"] = about["charge"]["provider_charge_id"].clone();
    }
    for (name, there) in [("shipping_option_id", "shipping_option_id"), ("subscription_expiration_date", "subscription_until_date")] {
        if !about[there].is_null() {
            out[name] = about[there].clone();
        }
    }
    for (name, there) in [("is_recurring", "recurring_used"), ("is_first_recurring", "recurring_init")] {
        if about[there] == true {
            out[name] = true.into();
        }
    }
    if about["info"].is_object() {
        out["order_info"] = order(&about["info"]);
    }
    out
}

pub fn shipping(update: &Value, from: Value) -> Value {
    json!({ "id": update["query_id"].to_string(), "from": from, "invoice_payload": text_in(&update["payload"]), "shipping_address": address(&update["shipping_address"]) })
}

pub fn checkout(update: &Value, from: Value) -> Value {
    let mut out = payment(update);
    out["id"] = update["query_id"].to_string().into();
    out["from"] = from;
    out
}

pub fn pressed(update: &Value, from: Value) -> Value {
    let mut out = json!({ "id": update["query_id"].to_string(), "from": from, "chat_instance": update["chat_instance"].to_string() });
    if let Some(data) = update["data"].as_str().and_then(from_base64) {
        match String::from_utf8(data) {
            Ok(text) => out["data"] = text.into(),
            Err(_) => out["data_base64"] = update["data"].clone(),
        }
    }
    if update["game_short_name"].is_string() {
        out["game_short_name"] = update["game_short_name"].clone();
    }
    if let Some(id) = inline_id(&update["msg_id"]) {
        out["inline_message_id"] = id.into();
    }
    out
}

pub fn asked(update: &Value, from: Value) -> Value {
    let mut out = json!({ "from": from, "query": update["query"] });
    if update["_"] == "updateBotInlineSend" {
        out["result_id"] = update["id"].clone();
        if let Some(id) = inline_id(&update["msg_id"]) {
            out["inline_message_id"] = id.into();
        }
    } else {
        out["id"] = update["query_id"].to_string().into();
        out["offset"] = update["offset"].clone();
        let place = match update["peer_type"]["_"].as_str().and_then(|n| n.strip_prefix("inlineQueryPeerType")) {
            Some("SameBotPM") => "sender",
            Some("PM" | "BotPM") => "private",
            Some("Chat") => "group",
            Some("Megagroup") => "supergroup",
            Some("Broadcast") => "channel",
            _ => "",
        };
        if !place.is_empty() {
            out["chat_type"] = place.into();
        }
    }
    if update["geo"].is_object() {
        out["location"] = json!({ "latitude": update["geo"]["lat"], "longitude": update["geo"]["long"] });
    }
    out
}

pub fn shared(action: &Value) -> Option<(&'static str, Value)> {
    let peers = action["peers"].as_array()?;
    let id = |p: &Value| match p["_"].as_str().unwrap_or("") {
        "requestedPeerChannel" => p["channel_id"].as_i64().map(|n| -CHANNEL_BASE - n),
        "requestedPeerChat" => p["chat_id"].as_i64().map(|n| -n),
        _ => p["user_id"].as_i64(),
    };
    let named = |p: &Value, name: &str| {
        let mut out = json!({});
        out[name] = id(p).into();
        for (name, value) in p.as_object().into_iter().flatten().filter(|(name, _)| ["first_name", "last_name", "username", "title"].contains(&name.as_str())) {
            out[name.as_str()] = value.clone();
        }
        out
    };
    let first = peers.first()?;
    if first["_"] == "requestedPeerUser" {
        let users: Vec<Value> = peers.iter().map(|p| named(p, "user_id")).collect();
        return Some(("users_shared", json!({ "request_id": action["button_id"], "users": users })));
    }
    let mut out = named(first, "chat_id");
    out["request_id"] = action["button_id"].clone();
    Some(("chat_shared", out))
}

pub fn invoice_in(media: &Value) -> Value {
    let mut out = json!({ "title": media["title"], "description": media["description"], "start_parameter": media["start_param"], "currency": media["currency"], "total_amount": media["total_amount"] });
    if !out["start_parameter"].is_string() {
        out["start_parameter"] = "".into();
    }
    out
}

fn code(payload: &Value) -> String {
    let data = payload.as_str().and_then(from_base64).unwrap_or_default();
    let mut out = Vec::new();
    match flate2::read::ZlibDecoder::new(&data[..]).take(BIGGEST_WIDGET_DATA).read_to_end(&mut out) {
        Ok(_) => String::from_utf8_lossy(&out).into_owned(),
        Err(_) => String::from_utf8_lossy(&data).into_owned(),
    }
}

pub fn widget(media: &Value) -> Value {
    let mut out = json!({ "html": code(&media["payload"]) });
    if let Some(id) = media["widget_id"].as_i64() {
        out["id"] = id.to_string().into();
    }
    for name in ["width", "height"] {
        if media[name].as_i64().is_some_and(|n| n > 0) {
            out[name] = media[name].clone();
        }
    }
    for name in WIDGET_DATA {
        if media[name].is_string() {
            out[name] = media[name].clone();
        }
    }
    out
}

pub fn widget_query(update: &Value, from: Value, chat: Option<Value>) -> Value {
    let about = &update["query_type"];
    let mut kind = match about["_"].as_str().unwrap_or("") {
        "widgetQueryTypeSignData" => json!({ "type": "sign_data", "wallet": crypto::of_user(&about["wallet"]), "sign_data": about["sign_data"]["data"] }),
        "widgetQueryTypeSentTransaction" => json!({ "type": "sent_transaction", "wallet": crypto::of_user(&about["wallet"]), "msg_hash": about["msg_hash"] }),
        _ => json!({ "type": "data" }),
    };
    if update["wallet_card"].is_object() {
        kind["wallet_card"] = crypto::card(&update["wallet_card"]);
    }
    let data = update["data"].as_str().and_then(from_base64).unwrap_or_default();
    let mut out = json!({ "id": update["query_id"].to_string(), "from": from, "type": kind, "data": String::from_utf8_lossy(&data) });
    if let Some(chat) = chat {
        out["chat"] = chat;
        out["message_id"] = update["msg_id"].clone();
    }
    if let Some(id) = inline_id(&update["inline_message_id"]) {
        out["inline_message_id"] = id.into();
    }
    if update["chat_instance"].is_i64() {
        out["chat_instance"] = update["chat_instance"].to_string().into();
    }
    if let Some(kind) = update["chat_type"].as_str().filter(|k| !k.is_empty() && out["inline_message_id"].is_string()) {
        out["chat_type"] = kind.into();
    }
    if let Some(id) = update["widget_id"].as_i64() {
        out["widget_id"] = id.to_string().into();
    }
    out
}
