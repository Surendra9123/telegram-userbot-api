// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::password::fresh;
use crate::accounts::{signin, Account, ApiError};
use crate::constants::texts::EMAIL_NOT_CONFIRMED;
use crate::engine::keys::secret;
use crate::methods::errors::plainly;
use crate::methods::params::{person, target, Params};
use crate::methods::table::picked;
use serde_json::{json, Value};
use std::rc::Rc;

fn named(e: &ApiError) -> &str {
    e.raw.split_once(' ').map_or("", |r| r.1)
}

pub async fn signed(me: &Rc<Account>, password: Option<String>, method: &str, ask: &mut Value) -> Result<Value, ApiError> {
    for again in [true, false] {
        let about = me.call("account.getPassword", &json!({})).await.map_err(|e| plainly(e, ""))?;
        ask["password"] = match &password {
            Some(password) if about["has_password"] == true => signin::proof(about, password.clone()).await?,
            None if about["has_password"] == true => return Err(ApiError::bad("the password of the account is needed.")),
            _ => json!({ "_": "inputCheckPasswordEmpty" }),
        };
        match me.call(method, ask).await {
            Err(e) if named(&e) == "SRP_ID_INVALID" && again => {}
            Err(e) if named(&e) == "PASSWORD_HASH_INVALID" => return Err(ApiError::bad("the password is wrong.").like(&e)),
            other => return other,
        }
    }
    Err(ApiError::new(500, "Internal Server Error: the password could not be checked."))
}

pub async fn state(me: &Rc<Account>) -> Result<Value, ApiError> {
    let about = me.call("account.getPassword", &json!({})).await.map_err(|e| plainly(e, ""))?;
    let mut out = picked(&about, &[("hint", "hint"), ("unconfirmed_recovery_email_pattern", "email_unconfirmed_pattern"), ("login_email_pattern", "login_email_pattern"), ("pending_reset_date", "pending_reset_date")]);
    out["has_password"] = (about["has_password"] == true).into();
    out["has_recovery_email"] = (about["has_recovery"] == true).into();
    Ok(out)
}

pub async fn change(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let about = me.call("account.getPassword", &json!({})).await.map_err(|e| plainly(e, ""))?;
    let new = params.whole_text("new_password").filter(|p| !p.is_empty());
    let mut settings = match new {
        Some(new) => {
            let random = secret::<32>().map_err(ApiError::from)?;
            let algo = about["new_algo"].clone();
            let work = tokio::task::spawn_blocking(move || fresh(&new, &algo, &random));
            let mut settings = work.await.map_err(|_| ApiError::new(500, "Internal Server Error: the password could not be made."))?.map_err(ApiError::bad)?;
            settings["hint"] = params.whole_text("hint").unwrap_or_default().into();
            settings
        }
        None if params.get("recovery_email").is_some() && params.get("new_password").is_none() => json!({ "_": "account.passwordInputSettings" }),
        None => json!({ "_": "account.passwordInputSettings", "new_algo": { "_": "passwordKdfAlgoUnknown" }, "new_password_hash": "", "hint": "" }),
    };
    if let Some(email) = params.text("recovery_email") {
        settings["email"] = email.into();
    }
    let mut ask = json!({ "new_settings": settings });
    match signed(me, params.whole_text("old_password"), "account.updatePasswordSettings", &mut ask).await {
        Err(e) if !named(&e).starts_with(EMAIL_NOT_CONFIRMED) => Err(plainly(e, "")),
        Ok(Value::Bool(false)) => Err(ApiError::bad("Telegram did not change the password.")),
        _ => state(me).await,
    }
}

pub async fn transfer(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "user_id": person(me, params, "user_id").await? });
    signed(me, params.whole_text("password"), "messages.editChatCreator", &mut ask).await.map_err(|e| plainly(e, "")).map(|_| true.into())
}
