// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::methods::messages::markup::PLACES;
use crate::schema::encode::from_base64;
use serde_json::{json, Value};

const KEYBOARD: [(&str, &str); 5] = [("resize_keyboard", "resize"), ("one_time_keyboard", "single_use"), ("is_persistent", "persistent"), ("selective", "selective"), ("force_reply", "force_reply")];

fn style(button: &Value, out: &mut Value) {
    let style = &button["style"];
    for (name, there) in [("primary", "bg_primary"), ("danger", "bg_danger"), ("success", "bg_success")] {
        if style[there] == true {
            out["style"] = name.into();
        }
    }
    if let Some(icon) = style["icon"].as_i64() {
        out["icon_custom_emoji_id"] = icon.to_string().into();
    }
}

fn button(button: &Value) -> Value {
    let mut out = json!({ "text": button["text"] });
    action(&button["type"], &mut out);
    style(button, &mut out);
    out
}

pub fn action(about: &Value, out: &mut Value) {
    match about["_"].as_str().unwrap_or("") {
        "inlineButtonTypeUrl" => out["url"] = about["url"].clone(),
        "inlineButtonTypeUrlAuth" => out["login_url"] = json!({ "url": about["url"] }),
        "inlineButtonTypeWebView" => out["web_app"] = json!({ "url": about["url"] }),
        "inlineButtonTypeCallback" => match about["data"].as_str().and_then(from_base64).and_then(|d| String::from_utf8(d).ok()) {
            Some(text) => out["callback_data"] = text.into(),
            None => out["callback_data_base64"] = about["data"].clone(),
        },
        "inlineButtonTypeGame" => out["callback_game"] = json!({}),
        "inlineButtonTypeBuy" => out["pay"] = true.into(),
        "inlineButtonTypeSwitchInline" if about["peer_types"].is_array() => {
            let mut chosen = json!({ "query": about["query"] });
            for (name, _) in PLACES.iter().filter(|p| about["peer_types"].as_array().is_some_and(|all| all.iter().any(|t| t["_"] == p.1))) {
                chosen[*name] = true.into();
            }
            out["switch_inline_query_chosen_chat"] = chosen;
        }
        "inlineButtonTypeSwitchInline" => out[if about["same_peer"] == true { "switch_inline_query_current_chat" } else { "switch_inline_query" }] = about["query"].clone(),
        "inlineButtonTypeUserProfile" => out["url"] = format!("tg://user?id={}", about["user_id"]).into(),
        "inlineButtonTypeCopy" => out["copy_text"] = json!({ "text": about["copy_text"] }),
        "buttonTypeRequestPhone" => out["request_contact"] = true.into(),
        "buttonTypeRequestGeoLocation" => out["request_location"] = true.into(),
        "buttonTypeSimpleWebView" => out["web_app"] = json!({ "url": about["url"] }),
        "inlineButtonTypeDisabled" => out["disabled"] = json!({}),
        _ => {}
    }
}

pub fn buttons(markup: &Value) -> Option<(&'static str, Value)> {
    let (name, list) = match markup["_"].as_str()? {
        "replyInlineMarkup" => ("reply_markup", "inline_keyboard"),
        "replyKeyboardMarkup" => ("reply_keyboard", "keyboard"),
        "replyKeyboardHide" => ("reply_keyboard", "remove_keyboard"),
        "replyKeyboardForceReply" => ("reply_keyboard", "force_reply"),
        _ => return None,
    };
    let row = |row: &Value| row["buttons"].as_array().into_iter().flatten().map(button).collect::<Value>();
    let mut out = json!({});
    out[list] = match markup["rows"].as_array() {
        Some(rows) => rows.iter().map(row).collect(),
        None => true.into(),
    };
    for (name, there) in KEYBOARD.iter().filter(|(_, there)| markup[*there] == true) {
        if name != &"one_time_keyboard" || list == "keyboard" {
            out[*name] = markup[*there].clone();
        }
    }
    if markup["placeholder"].is_string() {
        out["input_field_placeholder"] = markup["placeholder"].clone();
    }
    Some((name, out))
}
