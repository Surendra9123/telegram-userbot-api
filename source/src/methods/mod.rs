// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod account;
pub mod bots;
pub mod chats;
pub mod errors;
pub mod feed;
pub mod messages;
pub mod money;
pub mod params;
pub mod stickers;
pub mod stories;
pub mod table;

use crate::accounts::{Account, ApiError};
use crate::files;
use crate::methods::bots::business;
use crate::methods::params::Params;
use crate::storage::Change;
use crate::updates::{self, webhook};
use crate::utils::{self, log};
use serde_json::{json, Value};
use std::rc::Rc;

const ONLY_IN_GET_ME: [(&str, bool); 12] = [
    ("can_join_groups", true),
    ("can_read_all_group_messages", true),
    ("supports_guest_queries", false),
    ("supports_inline_queries", false),
    ("needs_inline_query_location", false),
    ("supports_join_request_queries", false),
    ("can_connect_to_business", false),
    ("can_manage_bots", false),
    ("has_main_web_app", false),
    ("has_topics_enabled", false),
    ("has_topic_sidebar", false),
    ("allows_users_to_create_topics", false),
];

const FOR_BOTS: [&str; 46] = [
    "answer", "approvesuggested", "close", "convertgift", "createinvoice", "declinesuggested", "deletebusiness", "deletemycommands", "editephemeral",
    "editmessagereplymarkup", "edituserstar", "getbusiness", "getgame", "getmanaged", "getmycommands", "getmydefault", "getchatmenu",
    "refund", "replacemanaged", "save", "sendgame", "sendinvoice", "setbusiness", "setchatmenu", "setmycommands", "setpassport",
    "deleteephemeral", "editmessagewidget", "editsharedwidget", "readbusiness", "removebusiness", "removechatverification", "removeuserverification",
    "sendchatjoinrequestwebapp", "sendmessagedraft", "sendrichmessagedraft", "sendsharedwidget", "sendwidget", "setgame", "setmanaged", "setmydefault",
    "setbotprofilewidget", "setuseremojistatus", "transferbusiness", "verifychat", "verifyuser",
];

const MOST_UPDATES: i64 = 100;
const SLOW: f64 = 10.0;
const WAITING: [&str; 5] = ["getUpdates", "receiveUpdates", "downloadFile", "uploadFile", "runHandler"];
const SHOWN: [&str; 12] = ["chat_id", "from_chat_id", "user_id", "message_id", "message_ids", "message_thread_id", "business_connection_id", "offset", "limit", "timeout", "handler", "drop_pending_updates"];

pub fn agreed(answer: Value) -> Value {
    (answer != false).into()
}

pub async fn set(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    errors::unchanged(me.call(method, &ask).await).map_err(|e| errors::plainly(e, "")).map(agreed)
}

pub async fn repeat(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    while me.call(method, &ask).await.map_err(|e| errors::plainly(e, ""))?["offset"].as_i64().unwrap_or(0) > 0 {}
    Ok(true.into())
}

pub fn shown(params: &Params) -> String {
    if !log::on(log::INFO) {
        return String::new();
    }
    let value = |name: &str, value: &Value| match value {
        Value::Number(_) | Value::Bool(_) if SHOWN.contains(&name) => format!("{name}={value}"),
        Value::String(text) if SHOWN.contains(&name) => format!("{name}={}", log::short(text)),
        _ => log::short(name),
    };
    params.all.iter().map(|(name, given)| value(name, given)).chain(params.files.keys().map(|name| format!("{} as a file", log::short(name)))).collect::<Vec<_>>().join(", ")
}

pub fn noted(me: &Account, method: &str, given: String, began: f64, done: Result<String, ApiError>) -> Result<String, ApiError> {
    let took = utils::now() - began;
    let method = log::short(method);
    match done {
        Ok(answer) => {
            let level = if took > SLOW && !WAITING.iter().any(|name| method.eq_ignore_ascii_case(name)) { log::INFO } else { log::DEBUG };
            crate::log_at!(level, "[{}] {method}({given}) took {:.0} ms, {} bytes", me.id, took * 1000.0, answer.len());
            Ok(answer)
        }
        Err(e) => {
            let level = if e.code == 500 { log::WARNING } else { log::INFO };
            let raw = if e.raw.is_empty() { String::new() } else { format!(", Telegram said {}", e.raw) };
            crate::log_at!(level, "[{}] {method}({given}) failed after {:.0} ms: {} {}{raw}", me.id, took * 1000.0, e.code, e.text);
            Err(ApiError { told: true, ..e })
        }
    }
}

pub async fn run(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    let (given, began) = (shown(&params), utils::now());
    let done = run_quietly(me, method, params).await;
    noted(me, method, given, began, done)
}

async fn run_quietly(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    #[cfg(feature = "fake")]
    return crate::checks::unread(method, params.all.keys().cloned().collect(), carry_out(me, method, params)).await.map_err(|e| if me.is_bot { of_a_bot(e) } else { e });
    #[cfg(not(feature = "fake"))]
    carry_out(me, method, params).await.map_err(|e| if me.is_bot { of_a_bot(e) } else { e })
}

fn of_a_bot(e: ApiError) -> ApiError {
    let text = match e.raw.split_once(' ').map_or("", |r| r.1) {
        "USER_IS_BLOCKED" => "Forbidden: bot was blocked by the user",
        "USER_IS_BOT" => "Forbidden: bot can't send messages to bots",
        "CHANNEL_PRIVATE" => "Forbidden: bot is not a member of the chat",
        "BOT_METHOD_INVALID" => "Bad Request: only user accounts can use this method, not bots",
        _ => return e,
    };
    ApiError { code: if text.starts_with('F') { 403 } else { 400 }, text: text.into(), ..e }
}

async fn carry_out(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    let method = method.to_ascii_lowercase();
    match params.text("business_connection_id").filter(|_| method != "getbusinessconnection") {
        Some(id) => Box::pin(business::within(me, &id, directly(me, &method, params))).await,
        None => directly(me, &method, params).await,
    }
}

async fn directly(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    if method == "getupdates" {
        return get_updates(me, &params).await;
    }
    match answer(me, method, &params).await? {
        Some(answer) => Ok(answer.to_string()),
        None if !me.is_bot && FOR_BOTS.iter().any(|start| method.starts_with(start)) => Err(ApiError::bad("only bots can use this method, not user accounts")),
        None => Err(ApiError::new(404, "Not Found: method not found")),
    }
}

async fn answer(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    let mut found = if me.is_bot { bots::run(me, method, p).await? } else { None };
    if found.is_none() {
        found = messages::run(me, method, p).await?;
    }
    if found.is_none() {
        found = chats::run(me, method, p).await?;
    }
    if found.is_none() {
        found = itself(me, method, p).await?;
    }
    if found.is_none() {
        found = account::run(me, method, p).await?;
    }
    if found.is_none() {
        found = bots::talk::run(me, method, p).await?;
    }
    if found.is_none() {
        found = stories::run(me, method, p).await?;
    }
    if found.is_none() {
        found = stickers::run(me, method, p).await?;
    }
    if found.is_none() {
        found = feed::run(me, method, p).await?;
    }
    if found.is_none() {
        found = money::run(me, method, p).await?;
    }
    Ok(found)
}

async fn itself(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getme" => {
            let found = me.call("users.getUsers", &json!({ "id": ["me"] })).await?;
            let mut user = me.peers.borrow().user(me.id);
            for (name, is) in ONLY_IN_GET_ME {
                user[name] = is.into();
            }
            if me.is_bot {
                bots::commands::name_of(&found[0]).into_iter().for_each(|(name, is)| user[name] = is.into());
            }
            user
        }
        "logout" => log_out(me).await?,
        "exportsessionstring" => export(me, p.flag("remove")).await?,
        "reconnect" => {
            me.reconnect();
            true.into()
        }
        "setproxy" => me.set_proxy(p)?,
        "deleteproxy" => me.delete_proxy(),
        "getproxy" => me.show_proxy(),
        "checkproxy" => me.check_proxy(p).await?,
        "setwebhook" => webhook::set(me, p).await?,
        "deletewebhook" => webhook::remove(me, p),
        "getwebhookinfo" => webhook::about(me),
        "getlimits" => me.show_limits(),
        _ => return Ok(None),
    }))
}

pub async fn raw(me: &Rc<Account>, method: &str, params: Params, dc: Option<i32>) -> Result<String, ApiError> {
    let (given, began, all) = (shown(&params), utils::now(), Value::Object(params.all));
    let done = match dc {
        Some(dc) => Box::pin(files::elsewhere(me, dc, method, &all)).await,
        None => me.call(method, &all).await,
    };
    let done = done.map(|v| v.to_string());
    noted(me, method, given, began, done)
}

pub fn allowed(params: &Params) -> Result<Option<Vec<String>>, ApiError> {
    let kinds = params.whole("allowed_updates")?.map(|v| match v {
        Value::Array(list) => Ok(list.iter().filter_map(|k| k.as_str().map(str::to_lowercase)).collect()),
        _ => Err(ApiError::bad("allowed_updates must be a list")),
    });
    kinds.transpose()
}

async fn get_updates(me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
    let kinds = allowed(params)?;
    let limit = params.int("limit").unwrap_or(MOST_UPDATES).clamp(1, MOST_UPDATES) as usize;
    let timeout = params.int("timeout").unwrap_or(0) as f64;
    let (_, found) = updates::next(me, params.int("offset").unwrap_or(0), limit, timeout, kinds, false).await?;
    Ok(format!("[{}]", found.into_iter().map(|u| u.1).collect::<Vec<_>>().join(",")))
}

pub async fn log_out(me: &Rc<Account>) -> Result<Value, ApiError> {
    if !me.is_refused() {
        me.call("auth.logOut", &json!({})).await?;
    }
    remove(me).await;
    crate::notice!("[{}] logged out", me.id);
    Ok(true.into())
}

async fn export(me: &Rc<Account>, and_remove: bool) -> Result<Value, ApiError> {
    if !me.app.cfg().session_strings {
        return Err(ApiError::new(403, "Forbidden: this server gives out no session strings"));
    }
    if let Some((_, why)) = me.refusal().filter(|_| me.is_refused()) {
        return Err(ApiError::new(401, format!("Unauthorized: {why}")));
    }
    let text = me.session().text();
    if and_remove {
        remove(me).await;
        crate::notice!("[{}] left this program with its session string, the login goes on", me.id);
    } else {
        crate::notice!("[{}] exported its session string", me.id);
    }
    Ok(text.into())
}

async fn remove(me: &Rc<Account>) {
    me.close();
    me.app.accounts.borrow_mut().remove(&*me.token.borrow());
    me.store.save(Change::Remove);
    me.store.flush().await;
}
