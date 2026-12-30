// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::constants::texts::UNKNOWN_SESSION;
use crate::methods::errors::plainly;
use crate::methods::params::Params;
use crate::methods::set;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn sessions(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("account.getAuthorizations", &json!({})).await?;
    let one = |s: &Value| {
        let mut out = json!({ "session_id": s["hash"].to_string() });
        for (name, there) in [("is_current", "current"), ("is_official_app", "official_app"), ("is_unconfirmed", "unconfirmed"), ("is_password_pending", "password_pending")] {
            out[name] = (s[there] == true).into();
        }
        for (name, there) in [("can_accept_secret_chats", "encrypted_requests_disabled"), ("can_accept_calls", "call_requests_disabled")] {
            out[name] = (s[there] != true).into();
        }
        for (name, there) in [("device", "device_model"), ("platform", "platform"), ("system_version", "system_version"), ("app_name", "app_name"), ("app_version", "app_version"), ("ip", "ip"), ("country", "country"), ("region", "region"), ("api_id", "api_id"), ("date", "date_created"), ("last_active_date", "date_active")] {
            out[name] = s[there].clone();
        }
        out
    };
    Ok(answer["authorizations"].as_array().into_iter().flatten().map(one).collect())
}

fn session(params: &Params) -> Result<i64, ApiError> {
    params.int("session_id").filter(|id| *id != 0).ok_or_else(|| ApiError::bad("session_id must be one of getMySessions, but not the current session."))
}

async fn change(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    match me.call(method, &ask).await {
        Ok(Value::Bool(false)) => Err(ApiError::bad(UNKNOWN_SESSION)),
        Err(e) if e.text.ends_with("HASH_INVALID") => Err(ApiError::bad(UNKNOWN_SESSION).like(&e)),
        done => done.map_err(|e| plainly(e, "")).map(|_| true.into()),
    }
}

pub async fn end_session(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    change(me, "account.resetAuthorization", json!({ "hash": session(params)? })).await
}

pub async fn end_others(me: &Rc<Account>) -> Result<Value, ApiError> {
    set(me, "auth.resetAuthorizations", json!({})).await
}

pub async fn confirm_session(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    change(me, "account.changeAuthorizationSettings", json!({ "hash": session(params)?, "confirmed": true })).await
}
