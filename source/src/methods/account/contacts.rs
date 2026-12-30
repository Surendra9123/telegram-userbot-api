// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::PAGE;
use crate::methods::chats::find::user;
use crate::methods::agreed;
use crate::methods::errors::plainly;
use crate::methods::params::{people, person, Params};
use crate::methods::table::text_of;
use crate::{shapes, utils};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn contacts(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("contacts.getContacts", &json!({ "hash": 0 })).await?;
    Ok(answer["users"].as_array().into_iter().flatten().map(|u| user(me, u)).collect())
}

pub async fn add_contact(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let text = |name: &str| params.text(name).unwrap_or_default();
    let first = params.text("first_name").ok_or_else(|| ApiError::bad("first_name is empty"))?;
    if params.get("user_id").is_some() {
        let id = person(me, params, "user_id").await?;
        let mut ask = json!({ "id": id, "first_name": first, "last_name": text("last_name"), "phone": text("phone_number"), "add_phone_privacy_exception": params.flag("share_phone_number") });
        if params.get("note").is_some() {
            ask["note"] = text_of(me, params, "note", "note_parse_mode", "note_entities")?;
        }
        me.call("contacts.addContact", &ask).await.map_err(|e| plainly(e, ""))?;
        return Ok(me.peers.borrow().user(id));
    }
    let phone = params.text("phone_number").ok_or_else(|| ApiError::bad("user_id or phone_number is needed."))?;
    let entry = json!({ "_": "inputPhoneContact", "client_id": utils::random_id(), "phone": phone, "first_name": first, "last_name": text("last_name") });
    let answer = me.call("contacts.importContacts", &json!({ "contacts": [entry] })).await?;
    match answer["users"].as_array().and_then(|u| u.first()) {
        Some(found) => Ok(user(me, found)),
        None => Err(ApiError::bad("this phone number has no Telegram account, or it cannot be found by number.")),
    }
}

pub async fn delete_contacts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    me.call("contacts.deleteContacts", &json!({ "id": people(me, params).await? })).await.map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn block(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let who = person(me, params, "user_id").await?;
    me.call(if on { "contacts.block" } else { "contacts.unblock" }, &json!({ "id": who })).await.map_err(|e| plainly(e, "")).map(agreed)
}

pub async fn blocked(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let offset = params.int("offset").unwrap_or(0).max(0);
    let answer = me.call("contacts.getBlocked", &json!({ "my_stories_from": params.flag("my_stories_only"), "offset": offset, "limit": params.limit(PAGE) })).await?;
    let peers = me.peers.borrow();
    let one = |found: &Value| {
        let mut out = json!({ "date": found["date"] });
        shapes::who(&mut out, chat_id_of(&found["peer_id"]).unwrap_or(0), &peers, ["user", "chat"]);
        out
    };
    let all: Vec<Value> = answer["blocked"].as_array().into_iter().flatten().map(one).collect();
    Ok(json!({ "total_count": answer["count"].as_i64().unwrap_or(offset + all.len() as i64), "blocked": all }))
}

pub async fn import(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(Value::Array(given)) = params.whole("contacts")? else { return Err(ApiError::bad("contacts must be a list.")) };
    let text = |one: &Value, name: &str| one[name].as_str().map_or_else(|| one[name].as_i64().map(|n| n.to_string()).unwrap_or_default(), str::to_string);
    let entry = |(i, one): (usize, &Value)| match (text(one, "phone_number"), text(one, "first_name")) {
        (phone, first) if !phone.is_empty() && !first.is_empty() => Ok(json!({ "_": "inputPhoneContact", "client_id": i, "phone": phone, "first_name": first, "last_name": text(one, "last_name") })),
        _ => Err(ApiError::bad("every contact needs phone_number and first_name.")),
    };
    let entries = given.iter().enumerate().map(entry).collect::<Result<Vec<_>, _>>()?;
    let answer = me.call("contacts.importContacts", &json!({ "contacts": entries })).await?;
    let list = |name: &str| answer[name].as_array().map_or(&[][..], Vec::as_slice);
    let users: Vec<Value> = list("users").iter().map(|u| user(me, u)).collect();
    let known = |i: usize| list("imported").iter().any(|c| c["client_id"] == i);
    let later = |i: usize| list("retry_contacts").iter().any(|c| *c == i);
    let phones = |wanted: &dyn Fn(usize) -> bool| given.iter().enumerate().filter(|(i, _)| wanted(*i)).map(|(_, one)| text(one, "phone_number")).collect::<Vec<_>>();
    Ok(json!({ "users": users, "not_found": phones(&|i| !known(i) && !later(i)), "try_later": phones(&later) }))
}
