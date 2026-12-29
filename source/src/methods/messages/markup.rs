// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::methods::params::Params;
use crate::schema::decode::base64_of;
use crate::schema::encode::{number, truth};
use serde_json::{json, Map, Value};

const STYLES: [(&str, &str); 3] = [("primary", "bg_primary"), ("danger", "bg_danger"), ("success", "bg_success")];
const PLACES: [(&str, &str); 4] = [
    ("allow_user_chats", "inlineQueryPeerTypePM"),
    ("allow_bot_chats", "inlineQueryPeerTypeBotPM"),
    ("allow_group_chats", "inlineQueryPeerTypeChat"),
    ("allow_channel_chats", "inlineQueryPeerTypeBroadcast"),
];

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string).or_else(|| value.is_number().then(|| value.to_string()))
}

fn yes(value: &Value) -> bool {
    truth(value).unwrap_or(false)
}

fn wrong(what: &str) -> ApiError {
    ApiError::bad(format!("can't parse reply keyboard markup: {what}"))
}

fn button(kind: &str, given: &Value, about: Value) -> Result<Value, ApiError> {
    let name = text(&given["text"]).filter(|t| !t.is_empty()).ok_or_else(|| wrong("the text of a button is empty"))?;
    let mut out = json!({ "_": kind, "text": name, "type": about });
    let mut look = Map::new();
    if let Some(style) = given["style"].as_str().filter(|s| !s.is_empty()) {
        let found = STYLES.iter().find(|s| s.0 == style).ok_or_else(|| wrong("style must be primary, danger or success"))?;
        look.insert(found.1.into(), true.into());
    }
    if let Some(icon) = number(&given["icon_custom_emoji_id"]) {
        look.insert("icon".into(), icon.into());
    }
    if !look.is_empty() {
        look.insert("_".into(), "keyboardButtonStyle".into());
        out["style"] = look.into();
    }
    Ok(out)
}

fn inline(given: &Value) -> Result<Value, ApiError> {
    button("keyboardInlineButton", given, action(given)?)
}

pub fn action(given: &Value) -> Result<Value, ApiError> {
    let has = |name: &str| text(&given[name]);
    Ok(if let Some(url) = has("url") {
        match url.strip_prefix("tg://user?id=").and_then(|id| id.parse::<i64>().ok()) {
            Some(id) => json!({ "_": "inputInlineButtonTypeUserProfile", "user_id": id }),
            None => json!({ "_": "inlineButtonTypeUrl", "url": url }),
        }
    } else if let Some(data) = has("callback_data") {
        json!({ "_": "inlineButtonTypeCallback", "data": base64_of(data.as_bytes()) })
    } else if let Some(data) = has("callback_data_base64") {
        json!({ "_": "inlineButtonTypeCallback", "data": data })
    } else if let Some(url) = text(&given["web_app"]["url"]) {
        json!({ "_": "inlineButtonTypeWebView", "url": url })
    } else if let Some(query) = has("switch_inline_query") {
        json!({ "_": "inlineButtonTypeSwitchInline", "query": query })
    } else if let Some(query) = has("switch_inline_query_current_chat") {
        json!({ "_": "inlineButtonTypeSwitchInline", "query": query, "same_peer": true })
    } else if given["switch_inline_query_chosen_chat"].is_object() {
        let chosen = &given["switch_inline_query_chosen_chat"];
        let mut places: Vec<Value> = PLACES.iter().filter(|p| yes(&chosen[p.0])).map(|p| json!({ "_": p.1 })).collect();
        for (name, kind) in [("allow_bot_chats", "inlineQueryPeerTypeSameBotPM"), ("allow_group_chats", "inlineQueryPeerTypeMegagroup")] {
            if yes(&chosen[name]) {
                places.push(json!({ "_": kind }));
            }
        }
        json!({ "_": "inlineButtonTypeSwitchInline", "query": text(&chosen["query"]).unwrap_or_default(), "peer_types": places })
    } else if let Some(copy) = text(&given["copy_text"]["text"]) {
        json!({ "_": "inlineButtonTypeCopy", "copy_text": copy })
    } else if yes(&given["pay"]) {
        json!({ "_": "inlineButtonTypeBuy" })
    } else if given["callback_game"].is_object() {
        json!({ "_": "inlineButtonTypeGame" })
    } else if let Some(url) = text(&given["login_url"]["url"]) {
        let login = &given["login_url"];
        let mut out = json!({ "_": "inputInlineButtonTypeUrlAuth", "url": url, "request_write_access": yes(&login["request_write_access"]) });
        out["bot"] = text(&login["bot_username"]).unwrap_or_else(|| "me".into()).into();
        if let Some(words) = text(&login["forward_text"]) {
            out["fwd_text"] = words.into();
        }
        out
    } else if given["disabled"].is_object() || yes(&given["disabled"]) {
        json!({ "_": "inlineButtonTypeDisabled" })
    } else {
        return Err(wrong("Text buttons are unallowed in the inline keyboard"));
    })
}

fn kind_of_chat(given: &Value) -> Value {
    let mut out = json!({ "_": if yes(&given["chat_is_channel"]) { "requestPeerTypeBroadcast" } else { "requestPeerTypeChat" } });
    for (name, there) in [("chat_is_forum", "forum"), ("chat_has_username", "has_username")] {
        if let Some(on) = truth(&given[name]).filter(|_| out["_"] == "requestPeerTypeChat" || there != "forum") {
            out[there] = on.into();
        }
    }
    if yes(&given["chat_is_created"]) {
        out["creator"] = true.into();
    }
    if yes(&given["bot_is_member"]) && out["_"] == "requestPeerTypeChat" {
        out["bot_participant"] = true.into();
    }
    out
}

fn plain(given: &Value) -> Result<Value, ApiError> {
    let short;
    let given = match given {
        Value::String(name) => {
            short = json!({ "text": name });
            &short
        }
        other => other,
    };
    let ask = |of: &Value, kind: Value| {
        let mut out = json!({ "_": "inputButtonTypeRequestPeer", "button_id": number(&of["request_id"]).unwrap_or(0), "peer_type": kind, "max_quantity": number(&of["max_quantity"]).unwrap_or(1).max(1) });
        for (names, there) in [(["request_name", "request_title"], "name_requested"), (["request_username", "request_username"], "username_requested"), (["request_photo", "request_photo"], "photo_requested")] {
            if names.iter().any(|n| yes(&of[*n])) {
                out[there] = true.into();
            }
        }
        out
    };
    let about = if yes(&given["request_contact"]) {
        json!({ "_": "buttonTypeRequestPhone" })
    } else if yes(&given["request_location"]) {
        json!({ "_": "buttonTypeRequestGeoLocation" })
    } else if given["request_poll"].is_object() {
        match given["request_poll"]["type"].as_str() {
            Some(kind @ ("quiz" | "regular")) => json!({ "_": "buttonTypeRequestPoll", "quiz": kind == "quiz" }),
            _ => json!({ "_": "buttonTypeRequestPoll" }),
        }
    } else if given["request_users"].is_object() {
        let of = &given["request_users"];
        let mut kind = json!({ "_": "requestPeerTypeUser" });
        for (name, there) in [("user_is_bot", "bot"), ("user_is_premium", "premium")] {
            if let Some(on) = truth(&of[name]) {
                kind[there] = on.into();
            }
        }
        ask(of, kind)
    } else if given["request_chat"].is_object() {
        ask(&given["request_chat"], kind_of_chat(&given["request_chat"]))
    } else if let Some(url) = text(&given["web_app"]["url"]) {
        json!({ "_": "buttonTypeSimpleWebView", "url": url })
    } else {
        json!({ "_": "buttonTypeDefault" })
    };
    button("keyboardButton", given, about)
}

fn rows(given: &Value, row: &str, one: fn(&Value) -> Result<Value, ApiError>) -> Result<Vec<Value>, ApiError> {
    let mut out = Vec::new();
    for given in given.as_array().ok_or_else(|| wrong("the keyboard must be a list of rows"))? {
        let buttons = given.as_array().ok_or_else(|| wrong("a row of the keyboard must be a list of buttons"))?;
        if !buttons.is_empty() {
            out.push(json!({ "_": row, "buttons": buttons.iter().map(one).collect::<Result<Vec<_>, _>>()? }));
        }
    }
    Ok(out)
}

fn copy_words(given: &Value, out: &mut Value) {
    if yes(&given["selective"]) {
        out["selective"] = true.into();
    }
    if let Some(hint) = text(&given["input_field_placeholder"]).filter(|h| !h.is_empty()) {
        out["placeholder"] = hint.into();
    }
}

pub fn markup(me: &Account, params: &Params) -> Result<Option<Value>, ApiError> {
    if params.get("reply_markup").is_some() && !me.is_bot {
        return Err(ApiError::bad("reply_markup is not possible, only bots can send buttons"));
    }
    params.whole("reply_markup")?.map_or(Ok(None), |given| read(&given))
}

pub fn read(given: &Value) -> Result<Option<Value>, ApiError> {
    if !given["inline_keyboard"].is_null() {
        let rows = rows(&given["inline_keyboard"], "keyboardInlineButtonRow", inline)?;
        return Ok((!rows.is_empty()).then(|| json!({ "_": "replyInlineMarkup", "rows": rows })));
    }
    if !given["keyboard"].is_null() {
        let mut out = json!({ "_": "replyKeyboardMarkup", "rows": rows(&given["keyboard"], "keyboardButtonRow", plain)? });
        for (name, there) in [("resize_keyboard", "resize"), ("one_time_keyboard", "single_use"), ("is_persistent", "persistent")] {
            if yes(&given[name]) {
                out[there] = true.into();
            }
        }
        copy_words(given, &mut out);
        return Ok(Some(out));
    }
    let name = match (yes(&given["remove_keyboard"]), yes(&given["force_reply"])) {
        (true, _) => "replyKeyboardHide",
        (_, true) => "replyKeyboardForceReply",
        _ if given.as_object().is_some_and(Map::is_empty) => return Ok(None),
        _ => return Err(wrong("inline_keyboard, keyboard, remove_keyboard or force_reply is needed")),
    };
    let mut out = json!({ "_": name });
    copy_words(given, &mut out);
    if name == "replyKeyboardHide" {
        out.as_object_mut().map(|o| o.remove("placeholder"));
    } else {
        out["single_use"] = true.into();
    }
    Ok(Some(out))
}

pub fn put(me: &Account, params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    if let Some(markup) = markup(me, params)? {
        ask["reply_markup"] = markup;
    }
    Ok(())
}
