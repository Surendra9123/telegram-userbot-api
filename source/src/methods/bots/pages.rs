// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::{inline_id, query_id, result, say};
use crate::accounts::{Account, ApiError};
use crate::methods::agreed;
use crate::methods::chats::members;
use crate::methods::errors::{plainly, unchanged};
use crate::methods::messages::markup;
use crate::methods::params::{person, Params};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn menu(me: &Rc<Account>, params: &Params, change: bool) -> Result<Value, ApiError> {
    let who = if params.get("chat_id").is_some() { person(me, params, "chat_id").await?.into() } else { json!({ "_": "inputUserEmpty" }) };
    if !change {
        let found = say(me, "bots.getBotMenuButton", json!({ "user_id": who })).await?;
        return Ok(match found["_"].as_str() {
            Some("botMenuButton") => json!({ "type": "web_app", "text": found["text"], "web_app": { "url": found["url"] } }),
            Some("botMenuButtonCommands") => json!({ "type": "commands" }),
            _ => json!({ "type": "default" }),
        });
    }
    let given = params.whole("menu_button")?.unwrap_or(Value::Null);
    let button = match given["type"].as_str() {
        None | Some("default") => json!({ "_": "botMenuButtonDefault" }),
        Some("commands") => json!({ "_": "botMenuButtonCommands" }),
        Some("web_app") if given["text"].is_string() && given["web_app"]["url"].is_string() => json!({ "_": "botMenuButton", "text": given["text"], "url": given["web_app"]["url"] }),
        _ => return Err(ApiError::bad("menu_button must be of the type commands, web_app or default.")),
    };
    say(me, "bots.setBotMenuButton", json!({ "user_id": who, "button": button })).await
}

pub async fn rights(me: &Rc<Account>, params: &Params, change: bool) -> Result<Value, ApiError> {
    let channels = params.flag("for_channels");
    if !change {
        let found = me.call("users.getFullUser", &json!({ "id": "me" })).await?;
        let about = &found["full_user"][if channels { "bot_broadcast_admin_rights" } else { "bot_group_admin_rights" }];
        return Ok(members::rights_shown(about, channels));
    }
    let given = Params { all: params.whole("rights")?.and_then(|r| r.as_object().cloned()).unwrap_or_default(), ..Params::default() };
    let method = if channels { "bots.setBotBroadcastDefaultAdminRights" } else { "bots.setBotGroupDefaultAdminRights" };
    let answer = me.call(method, &json!({ "admin_rights": members::rights_given(&given) })).await;
    unchanged(answer).map(agreed).map_err(|e| plainly(e, ""))
}

pub async fn web_app(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "bot_query_id": params.needed("web_app_query_id")?, "result": result(me, params.whole("result")?.unwrap_or(Value::Null)).await? });
    let answer = say(me, "messages.sendWebViewResultMessage", ask).await?;
    Ok(inline_id(&answer["msg_id"]).map_or(json!({}), |id| json!({ "inline_message_id": id })))
}

pub async fn guest(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "query_id": query_id(params, "guest_query_id")?, "result": result(me, params.whole("result")?.unwrap_or(Value::Null)).await? });
    let answer = say(me, "messages.setBotGuestChatResult", ask).await?;
    Ok(json!({ "inline_message_id": inline_id(&answer) }))
}

pub async fn prepared(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut kinds = Vec::new();
    for (name, all) in [
        ("allow_user_chats", &["PM"][..]),
        ("allow_bot_chats", &["BotPM", "SameBotPM"][..]),
        ("allow_group_chats", &["Chat", "Megagroup"][..]),
        ("allow_channel_chats", &["Broadcast"][..]),
    ] {
        if params.flag(name) {
            kinds.extend(all.iter().map(|kind| json!({ "_": format!("inlineQueryPeerType{kind}") })));
        }
    }
    let mut ask = json!({ "user_id": person(me, params, "user_id").await?, "result": result(me, params.whole("result")?.unwrap_or(Value::Null)).await? });
    if !kinds.is_empty() {
        ask["peer_types"] = kinds.into();
    }
    let answer = say(me, "messages.savePreparedInlineMessage", ask).await?;
    Ok(json!({ "id": answer["id"], "expiration_date": answer["expire_date"] }))
}

pub async fn prepared_button(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = params.whole("button")?.unwrap_or(Value::Null);
    let markup = markup::read(&json!({ "keyboard": [[given]] }))?.unwrap_or(Value::Null);
    let answer = say(me, "bots.requestWebViewButton", json!({ "user_id": person(me, params, "user_id").await?, "button": markup["rows"][0]["buttons"][0] })).await?;
    Ok(json!({ "id": answer["webapp_req_id"] }))
}

pub async fn wish(me: &Rc<Account>, params: &Params, open: bool) -> Result<Value, ApiError> {
    let answer = match (open, params.text("result").as_deref()) {
        (true, _) => json!({ "_": "joinChatBotResultWebView", "url": params.needed("web_app_url")? }),
        (_, Some("approve" | "approved")) => json!({ "_": "joinChatBotResultApproved" }),
        (_, Some("decline" | "declined")) => json!({ "_": "joinChatBotResultDeclined" }),
        (_, Some("queue" | "queued")) => json!({ "_": "joinChatBotResultQueued" }),
        _ => return Err(ApiError::bad("result must be approve, decline or queue.")),
    };
    say(me, "bots.setJoinChatResults", json!({ "query_id": query_id(params, "chat_join_request_query_id")?, "result": answer })).await
}
