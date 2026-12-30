// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::say;
use crate::accounts::{Account, ApiError};
use crate::constants::names::{PASSPORT_INPUTS, PASSPORT_PROBLEMS};
use crate::methods::params::{person, Params};
use crate::schema::encode::from_base64;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn passport(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(Value::Array(given)) = params.whole("errors")? else { return Err(ApiError::bad("errors must be a list.")) };
    let mut all = Vec::new();
    for one in &given {
        let source = PASSPORT_PROBLEMS.iter().find(|p| one["source"] == p.0).ok_or_else(|| ApiError::bad("source of an error is unknown."))?;
        let kind = PASSPORT_INPUTS.iter().find(|p| one["type"] == p.0).ok_or_else(|| ApiError::bad("type of an error is unknown."))?;
        let hash = |value: &Value| value.as_str().filter(|h| from_base64(h).is_some()).map(Value::from).ok_or_else(|| ApiError::bad("the hash of an error is wrong."));
        let mut out = json!({ "_": format!("secureValueError{}", source.1), "type": { "_": format!("secureValueType{}", kind.1) }, "text": one["message"] });
        match source.0 {
            "data" => {
                out["data_hash"] = hash(&one["data_hash"])?;
                out["field"] = one["field_name"].clone();
            }
            "files" | "translation_files" => out["file_hash"] = one["file_hashes"].as_array().into_iter().flatten().map(hash).collect::<Result<Vec<_>, _>>()?.into(),
            "unspecified" => out["hash"] = hash(&one["element_hash"])?,
            _ => out["file_hash"] = hash(&one["file_hash"])?,
        }
        all.push(out);
    }
    say(me, "users.setSecureValueErrors", json!({ "id": person(me, params, "user_id").await?, "errors": all })).await
}
