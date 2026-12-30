// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::methods::account::password::signed;
use crate::methods::errors::{friendly, plainly, unknown_number};
use crate::methods::messages::history::fetch;
use crate::methods::messages::send::{self, chat, deliver, message_of, reply_to};
use crate::methods::params::{person, target, Params};
use crate::methods::table;
use crate::schema::decode::base64_of;
use crate::schema::encode::from_base64;
use crate::shapes::button::buttons;
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

const KINDS: [(&str, &str); 7] = [
    ("Url", "url"),
    ("UrlAuth", "login_url"),
    ("WebView", "web_app"),
    ("SwitchInline", "switch_inline_query"),
    ("UserProfile", "url"),
    ("Copy", "copy_text"),
    ("Buy", "pay"),
];

const LIMIT: f64 = 30.0;

pub async fn web_app(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let bot = target(me, params, "bot").await?;
    let platform = params.text("platform").unwrap_or_else(|| "android".into());
    if params.flag("is_simple") {
        let mut ask = json!({ "bot": bot, "platform": platform, "from_side_menu": params.flag("from_menu") });
        for (name, there) in [("url", "url"), ("start_parameter", "start_param")] {
            if let Some(text) = params.text(name) {
                ask[there] = text.into();
            }
        }
        let answer = me.call("messages.requestSimpleWebView", &ask).await.map_err(|e| plainly(e, ""))?;
        return Ok(json!({ "url": answer["url"], "date": utils::wall() as i64 }));
    }
    let chat = if params.get("chat_id").is_some() { target(me, params, "chat_id").await? } else { bot };
    let mut ask = json!({ "peer": chat, "platform": platform });
    for (name, there) in [("from_menu", "from_bot_menu"), ("allow_write_access", "write_allowed")] {
        if params.flag(name) {
            ask[there] = true.into();
        }
    }
    if let (Some(reply), _) = reply_to(me, params)? {
        ask["reply_to"] = reply;
    }
    if let Some(start) = params.text("start_parameter") {
        ask["start_param"] = start.into();
    }
    let method = match (params.text("url"), params.text("name")) {
        (None, None) if params.flag("from_menu") => {
            ask["bot"] = bot.into();
            "messages.requestWebView"
        }
        (Some(url), _) => {
            ask["bot"] = bot.into();
            ask["url"] = url.into();
            "messages.requestWebView"
        }
        (None, Some(name)) => {
            ask["app"] = json!({ "_": "inputBotAppShortName", "bot_id": bot, "short_name": name });
            "messages.requestAppWebView"
        }
        _ => {
            ask["bot"] = bot.into();
            "messages.requestMainWebView"
        }
    };
    let answer = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(json!({ "url": answer["url"], "date": utils::wall() as i64 }))
}

fn wanted(params: &Params, rows: &Value) -> Result<(usize, usize), ApiError> {
    let place = |name: &str| params.int(name).and_then(|n| usize::try_from(n).ok());
    if let (Some(row), column) = (place("row"), place("column").unwrap_or(0)) {
        return Ok((row, column));
    }
    let text = params.text("text").ok_or_else(|| ApiError::bad("text, callback_data or row and column of the button is needed"))?;
    let all = rows.as_array().into_iter().flatten().enumerate();
    let mut places = all.flat_map(|(r, row)| row["buttons"].as_array().into_iter().flatten().enumerate().map(move |(c, b)| (r, c, b["text"].as_str().unwrap_or("").trim())));
    places.find(|(.., label)| *label == text).map(|(r, c, _)| (r, c)).ok_or_else(|| ApiError::bad("the message has no such button"))
}

async fn press(me: &Rc<Account>, chat: i64, id: i64, about: Value, password: Option<String>) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": chat, "msg_id": id });
    match about {
        Value::Null => ask["game"] = true.into(),
        data => ask["data"] = data,
    }
    let answer = match password {
        None => me.call("messages.getBotCallbackAnswer", &ask).await,
        password => signed(me, password, "messages.getBotCallbackAnswer", &mut ask).await,
    };
    let answer = answer.map_err(|e| match e.text.ends_with("BOT_RESPONSE_TIMEOUT") {
        true => ApiError::new(504, "Gateway Timeout: the button was pressed, but the bot did not answer in time"),
        false => plainly(e, ""),
    })?;
    let mut out = json!({ "type": "callback", "show_alert": answer["alert"] == true });
    for (name, there) in [("text", "message"), ("url", "url")] {
        if answer[there].is_string() {
            out[name] = answer[there].clone();
        }
    }
    Ok(out)
}

pub async fn click(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = (target(me, params, "chat_id").await?, params.message_id()?);
    let password = params.whole_text("password");
    let given = match (params.whole_text("callback_data"), params.text("callback_data_base64")) {
        (Some(text), _) => Some(text.into_bytes()),
        (_, Some(text)) => Some(from_base64(&text).ok_or_else(|| ApiError::bad("callback_data_base64 is wrong"))?),
        _ => None,
    };
    if let Some(data) = given {
        return press(me, chat, id, base64_of(&data).into(), password).await;
    }
    let message = fetch(me, chat, &[id]).await?.pop().ok_or_else(|| ApiError::bad("message not found"))?;
    let markup = &message["reply_markup"];
    let (row, column) = wanted(params, &markup["rows"])?;
    let button = &markup["rows"][row]["buttons"][column];
    let kind = button["type"]["_"].as_str().ok_or_else(|| ApiError::bad("the message has no such button"))?;
    let shown = buttons(markup).map_or(Value::Null, |(_, mut all)| match all.get_mut("inline_keyboard") {
        Some(rows) => rows[row][column].take(),
        None => all["keyboard"][row][column].take(),
    });
    let mut out = match kind.strip_prefix("inlineButtonType") {
        Some("Callback") if button["type"]["requires_password"] == true && password.is_none() => return Err(ApiError::bad("this button wants the password of the account, press it in a Telegram app")),
        Some("Callback") => press(me, chat, id, button["type"]["data"].clone(), password).await?,
        Some("Game") => press(me, chat, id, Value::Null, None).await?,
        Some(other) => json!({ "type": KINDS.iter().find(|k| k.0 == other).map_or("unknown", |k| k.1) }),
        None if kind == "buttonTypeDefault" => {
            let mut say = json!({ "chat_id": chat, "text": button["text"] });
            if chat < 0 {
                say["reply_parameters"] = json!({ "message_id": id, "allow_sending_without_reply": true });
            }
            let say = Params { all: say.as_object().cloned().unwrap_or_default(), ..Params::default() };
            json!({ "type": "message", "message": send::message(me, &say).await? })
        }
        None => return Err(ApiError::bad("this button only works in a Telegram app")),
    };
    out["button"] = shown;
    Ok(out)
}

pub async fn inline_results(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let bot = person(me, params, "bot").await?;
    let mut ask = json!({ "bot": bot, "peer": "inputPeerEmpty", "query": params.whole_text("query").unwrap_or_default(), "offset": params.text("offset").unwrap_or_default() });
    if params.get("chat_id").is_some() {
        ask["peer"] = target(me, params, "chat_id").await?.into();
    }
    let answer = me.call("messages.getInlineBotResults", &ask).await.map_err(|e| match e.text.rsplit(": ").next() {
        Some("BOT_RESPONSE_TIMEOUT") => ApiError::new(504, "Gateway Timeout: the bot did not answer in time"),
        Some("BOT_INLINE_DISABLED") => ApiError::bad("this bot has no inline mode"),
        Some("BOT_INVALID") => ApiError::bad("this is not a bot"),
        _ => plainly(e, ""),
    })?;
    let one = |r: &Value| {
        let mut out = json!({ "id": r["id"], "type": r["type"] });
        for name in ["title", "description", "url"] {
            if r[name].is_string() {
                out[name] = r[name].clone();
            }
        }
        if r["send_message"]["message"].as_str().is_some_and(|t| !t.is_empty()) {
            out["message_text"] = r["send_message"]["message"].clone();
        }
        out
    };
    let results: Vec<Value> = answer["results"].as_array().into_iter().flatten().map(one).collect();
    let mut out = json!({ "query_id": answer["query_id"].to_string(), "results": results });
    if answer["next_offset"].as_str().is_some_and(|o| !o.is_empty()) {
        out["next_offset"] = answer["next_offset"].clone();
    }
    Ok(out)
}

pub async fn send_result(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let to = chat(me, params)?;
    me.find_chat(to).await?;
    let query = params.int("query_id").ok_or_else(|| ApiError::bad("query_id is empty"))?;
    let result = params.whole_text("result_id").ok_or_else(|| ApiError::bad("result_id is empty"))?;
    let random_id = utils::random_id();
    let mut ask = json!({ "peer": to, "random_id": random_id, "query_id": query, "id": result });
    for (name, there) in [("disable_notification", "silent"), ("hide_via_bot", "hide_via")] {
        if params.flag(name) {
            ask[there] = true.into();
        }
    }
    for (name, there) in [("schedule_date", "schedule_date"), ("paid_message_star_count", "allow_paid_stars")] {
        if let Some(n) = params.int(name).filter(|n| *n > 0) {
            ask[there] = n.into();
        }
    }
    let answer = deliver(me, params, "messages.sendInlineBotResult", &mut ask, LIMIT).await.map_err(|e| friendly(e, "text"))?;
    message_of(me, &answer, random_id).ok_or_else(unknown_number)
}

fn not_a_bot() -> ApiError {
    ApiError::bad("this is not a bot")
}

pub async fn start_bot(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let bot = person(me, params, "chat_id").await?;
    let random_id = utils::random_id();
    let Some(start) = params.text("start_parameter") else {
        if me.peers.borrow().user(bot)["is_bot"] != true {
            return Err(not_a_bot());
        }
        let all = json!({ "chat_id": bot, "text": "/start" }).as_object().cloned().unwrap_or_default();
        return send::message(me, &Params { all, files: Default::default() }).await;
    };
    let ask = json!({ "bot": bot, "peer": bot, "random_id": random_id, "start_param": start });
    let answer = me.call("messages.startBot", &ask).await.map_err(|e| match e.text.ends_with("BOT_INVALID") {
        true => not_a_bot(),
        false => plainly(e, ""),
    })?;
    message_of(me, &answer, random_id).ok_or_else(unknown_number)
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "startbot" => start_bot(me, p).await?,
        "clickbutton" => click(me, p).await?,
        "getinlinebotresults" => inline_results(me, p).await?,
        "sendinlinebotresult" => send_result(me, p).await?,
        "getwebappurl" => web_app(me, p).await?,
        _ => return table::run(me, super::ROWS, method, p).await,
    }))
}
