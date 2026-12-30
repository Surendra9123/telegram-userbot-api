// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::say;
use crate::accounts::{Account, ApiError};
use crate::methods::params::{person, target, Params};
use crate::schema::encode::from_base64;
use serde_json::{json, Value};
use std::rc::Rc;

async fn scope(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = params.whole("scope")?.unwrap_or_else(|| json!({ "type": "default" }));
    let inside = Params { all: given.as_object().cloned().unwrap_or_default(), ..Params::default() };
    let name = match inside.text("type").as_deref() {
        Some("default") => return Ok(json!({ "_": "botCommandScopeDefault" })),
        Some("all_private_chats") => return Ok(json!({ "_": "botCommandScopeUsers" })),
        Some("all_group_chats") => return Ok(json!({ "_": "botCommandScopeChats" })),
        Some("all_chat_administrators") => return Ok(json!({ "_": "botCommandScopeChatAdmins" })),
        Some("chat") => "botCommandScopePeer",
        Some("chat_administrators") => "botCommandScopePeerAdmins",
        Some("chat_member") => "botCommandScopePeerUser",
        _ => return Err(ApiError::bad("can't parse BotCommandScope: unsupported type specified")),
    };
    let mut out = json!({ "_": name, "peer": target(me, &inside, "chat_id").await? });
    if name == "botCommandScopePeerUser" {
        out["user_id"] = person(me, &inside, "user_id").await?.into();
    }
    Ok(out)
}

pub async fn commands(me: &Rc<Account>, params: &Params, what: &str) -> Result<Value, ApiError> {
    let mut ask = json!({ "scope": scope(me, params).await?, "lang_code": params.text("language_code").unwrap_or_default() });
    let method = match what {
        "get" => "bots.getBotCommands",
        "delete" => "bots.resetBotCommands",
        _ => {
            let given = params.whole("commands")?.unwrap_or(Value::Null);
            let word = |c: &Value, name: &str| c[name].as_str().map(|t| t.trim().trim_start_matches('/').to_string()).filter(|t| !t.is_empty());
            let one = |c: &Value| Some(json!({ "_": "botCommand", "command": word(c, "command")?.to_lowercase(), "description": word(c, "description")? }));
            let all = given.as_array().and_then(|all| all.iter().map(one).collect::<Option<Vec<_>>>());
            ask["commands"] = all.ok_or_else(|| ApiError::bad("commands must be a list of objects with command and description."))?.into();
            "bots.setBotCommands"
        }
    };
    let answer = say(me, method, ask).await?;
    let one = |c: &Value| json!({ "command": c["command"], "description": c["description"] });
    Ok(if what == "get" { answer.as_array().into_iter().flatten().map(one).collect() } else { answer })
}

pub async fn about(me: &Rc<Account>, params: &Params, name: &str, set: bool) -> Result<Value, ApiError> {
    let there = match name {
        "short_description" => "about",
        other => other,
    };
    let mut ask = json!({ "lang_code": params.text("language_code").unwrap_or_default() });
    if params.get("bot_user_id").is_some() {
        ask["bot"] = target(me, params, "bot_user_id").await?.into();
    }
    if set {
        ask[there] = params.whole_text(name).unwrap_or_default().into();
        return say(me, "bots.setBotInfo", ask).await;
    }
    let answer = say(me, "bots.getBotInfo", ask).await?;
    let mut out = json!({});
    out[name] = answer[there].as_str().unwrap_or("").into();
    Ok(out)
}

pub fn text_in(bytes: &Value) -> String {
    String::from_utf8_lossy(&bytes.as_str().and_then(from_base64).unwrap_or_default()).into_owned()
}

pub fn name_of(me: &Value) -> [(&'static str, bool); 3] {
    [("can_join_groups", me["bot_nochats"] != true), ("can_read_all_group_messages", me["bot_chat_history"] == true), ("supports_inline_queries", me["bot_inline_placeholder"].is_string())]
}
