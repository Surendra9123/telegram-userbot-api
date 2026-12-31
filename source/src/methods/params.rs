// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::files::source::Given;
use crate::files::watch::Watch;
use crate::schema::encode::{number, truth};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Default)]
pub struct Attached {
    pub given: HashMap<String, Given>,
    pub watch: Watch,
}

pub type Files = Rc<Attached>;

#[derive(Default)]
pub struct Params {
    pub all: Map<String, Value>,
    pub files: Files,
}

impl Params {
    pub fn watch(&self) -> Option<&Watch> {
        Some(&self.files.watch)
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        #[cfg(feature = "fake")]
        crate::checks::read(name);
        self.all.get(name).filter(|v| !v.is_null() && v.as_str() != Some(""))
    }

    pub fn whole_text(&self, name: &str) -> Option<String> {
        match self.get(name)? {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }

    pub fn text(&self, name: &str) -> Option<String> {
        self.whole_text(name).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }

    pub fn int(&self, name: &str) -> Option<i64> {
        self.get(name).and_then(number)
    }

    pub fn precise(&self, name: &str) -> Result<Option<i64>, ApiError> {
        self.get(name).map(|value| number(value).ok_or_else(|| ApiError::bad(format!("{name} must be a whole number.")))).transpose()
    }

    pub fn flag(&self, name: &str) -> bool {
        self.get(name).and_then(truth).unwrap_or(false)
    }

    pub fn real(&self, name: &str) -> Option<f64> {
        self.get(name).and_then(|v| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())).filter(|n: &f64| n.is_finite())
    }

    pub fn needed(&self, name: &str) -> Result<String, ApiError> {
        self.text(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")))
    }

    pub fn limit(&self, most: i64) -> i64 {
        self.int("limit").unwrap_or(most).clamp(1, most)
    }

    pub fn message_id(&self) -> Result<i64, ApiError> {
        self.int("message_id").filter(|n| *n > 0).ok_or_else(|| ApiError::bad("message identifier is not specified"))
    }

    pub fn ids(&self, name: &str) -> Result<Vec<i64>, ApiError> {
        let wrong = || ApiError::bad(format!("{name} must be a list of numbers."));
        match self.whole(name)? {
            Some(Value::Array(all)) => all.iter().map(|v| number(v).ok_or_else(wrong)).collect(),
            Some(one) => number(&one).map(|n| vec![n]).ok_or_else(wrong),
            None => Err(ApiError::bad(format!("{name} is empty"))),
        }
    }

    pub fn whole(&self, name: &str) -> Result<Option<Value>, ApiError> {
        match self.get(name) {
            Some(Value::String(s)) => serde_json::from_str(s).map(Some).map_err(|_| ApiError::bad(format!("can't parse {name} JSON object"))),
            other => Ok(other.cloned()),
        }
    }
}

pub async fn target(me: &Rc<Account>, params: &Params, name: &str) -> Result<i64, ApiError> {
    target_of(me, params.get(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")))?).await
}

pub async fn target_of(me: &Rc<Account>, who: &Value) -> Result<i64, ApiError> {
    me.find_chat(who).await?;
    me.peers.borrow().id_of(who).map_err(|_| ApiError::bad("chat not found"))
}

pub async fn person(me: &Rc<Account>, params: &Params, name: &str) -> Result<i64, ApiError> {
    target(me, params, name).await.map_err(|e| if e.text.ends_with("chat not found") { ApiError::bad("user not found").like(&e) } else { e })
}

pub async fn people(me: &Rc<Account>, params: &Params) -> Result<Vec<i64>, ApiError> {
    let given = match params.whole("user_ids")? {
        Some(Value::Array(all)) => all,
        Some(one) => vec![one],
        None if params.get("user_id").is_some() => params.get("user_id").cloned().into_iter().collect(),
        None => return Err(ApiError::bad("user_ids is empty")),
    };
    let mut out = Vec::new();
    for who in given {
        let one = Params { all: [("user_id".to_string(), who)].into_iter().collect(), files: Files::default() };
        out.push(person(me, &one, "user_id").await?);
    }
    Ok(out)
}

pub async fn chats_in(me: &Rc<Account>, params: &Params, name: &str) -> Result<Vec<i64>, ApiError> {
    let given = match params.get(name) {
        None => return Ok(Vec::new()),
        Some(Value::String(text)) if !text.starts_with('[') => vec![text.clone().into()],
        Some(_) => match params.whole(name)? {
            Some(Value::Array(all)) => all,
            other => other.into_iter().collect(),
        },
    };
    let mut out = Vec::new();
    for who in given {
        out.push(target_of(me, &who).await?);
    }
    Ok(out)
}
