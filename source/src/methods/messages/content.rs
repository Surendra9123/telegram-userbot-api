// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::media::{self, sent};
use super::send::{chat, formatted};
use crate::accounts::{Account, ApiError};
use crate::constants::telegram::FOREVER;
use crate::methods::params::Params;
use crate::schema::encode::{number, truth};
use crate::text;
use serde_json::{json, Value};
use std::rc::Rc;

pub fn point(params: &Params) -> Result<Value, ApiError> {
    let real = |name: &str| params.real(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")));
    let mut out = json!({ "_": "inputGeoPoint", "lat": real("latitude")?, "long": real("longitude")? });
    if let Some(radius) = params.real("horizontal_accuracy").filter(|r| *r > 0.0) {
        out["accuracy_radius"] = (radius.ceil() as i64).into();
    }
    Ok(out)
}

pub fn live(params: &Params, point: Value) -> Value {
    let mut out = json!({ "_": "inputMediaGeoLive", "geo_point": point });
    for (name, there) in [("live_period", "period"), ("heading", "heading"), ("proximity_alert_radius", "proximity_notification_radius")] {
        if let Some(n) = params.int(name).filter(|n| *n > 0) {
            out[there] = n.min(FOREVER).into();
        }
    }
    out
}

fn place(params: &Params) -> Result<Value, ApiError> {
    let point = point(params)?;
    Ok(match params.int("live_period").filter(|n| *n > 0) {
        Some(_) => live(params, point),
        None => json!({ "_": "inputMediaGeoPoint", "geo_point": point }),
    })
}

fn venue(params: &Params) -> Result<Value, ApiError> {
    let google = params.text("google_place_id").is_some();
    let (provider, id, kind) = if google { ("gplaces", "google_place_id", "google_place_type") } else { ("foursquare", "foursquare_id", "foursquare_type") };
    let text = |name: &str| params.text(name).unwrap_or_default();
    let provider = if text(id).is_empty() { "" } else { provider };
    Ok(json!({ "_": "inputMediaVenue", "geo_point": point(params)?, "title": params.needed("title")?, "address": params.needed("address")?, "provider": provider, "venue_id": text(id), "venue_type": text(kind) }))
}

fn contact(params: &Params) -> Result<Value, ApiError> {
    let text = |name: &str| params.text(name).unwrap_or_default();
    Ok(json!({ "_": "inputMediaContact", "phone_number": params.needed("phone_number")?, "first_name": params.needed("first_name")?, "last_name": text("last_name"), "vcard": text("vcard") }))
}

fn words(me: &Account, given: &Value, name: &str, mode: &str, entities: &str, what: &str) -> Result<Value, ApiError> {
    let text = given[name].as_str().map(str::to_string).or_else(|| number(&given[name]).map(|n| n.to_string())).unwrap_or_default();
    let (text, spans) = formatted(text, given[mode].as_str().unwrap_or(""), &given[entities])?;
    if text.is_empty() {
        return Err(ApiError::bad(format!("{what} must be non-empty")));
    }
    Ok(json!({ "_": "textWithEntities", "text": text, "entities": text::to_telegram(&spans, &me.peers.borrow()) }))
}

fn whole(params: &Params, names: &[&str]) -> Result<Value, ApiError> {
    let mut out = Value::Object(params.all.clone());
    for name in names {
        out[*name] = params.whole(name)?.unwrap_or(Value::Null);
    }
    Ok(out)
}

fn poll(me: &Account, params: &Params) -> Result<Value, ApiError> {
    let given = whole(params, &["options", "question_entities", "explanation_entities", "correct_option_ids", "country_codes"])?;
    let options = given["options"].as_array().filter(|o| !o.is_empty()).ok_or_else(|| ApiError::bad("options must be a list of answers."))?;
    let answer = |option: &Value| {
        let option = if option.is_object() { option.clone() } else { json!({ "text": option }) };
        words(me, &option, "text", "text_parse_mode", "text_entities", "poll options").map(|text| json!({ "_": "inputPollAnswer", "text": text }))
    };
    let answers = options.iter().map(answer).collect::<Result<Vec<_>, _>>()?;
    let quiz = match params.text("type").as_deref() {
        None | Some("regular") => false,
        Some("quiz") => true,
        _ => return Err(ApiError::bad("unsupported poll type specified")),
    };
    let flag = |name: &str, usual: bool| if params.get(name).is_some() { params.flag(name) } else { usual };
    let mut poll = json!({
        "_": "poll", "id": 0, "hash": 0, "answers": answers, "quiz": quiz,
        "question": words(me, &given, "question", "question_parse_mode", "question_entities", "poll question")?,
        "closed": params.flag("is_closed"), "public_voters": !flag("is_anonymous", true), "multiple_choice": params.flag("allows_multiple_answers"),
        "open_answers": params.flag("allow_adding_options"), "revoting_disabled": !flag("allows_revoting", !quiz), "shuffle_answers": params.flag("shuffle_options"),
        "hide_results_until_close": params.flag("hide_results_until_closes"), "subscribers_only": params.flag("members_only"),
    });
    for (name, there) in [("open_period", "close_period"), ("close_date", "close_date")] {
        if let Some(n) = params.int(name).filter(|n| *n > 0) {
            poll[there] = n.into();
        }
    }
    if given["country_codes"].as_array().is_some_and(|c| !c.is_empty()) {
        poll["countries_iso2"] = given["country_codes"].clone();
    }
    let mut out = json!({ "_": "inputMediaPoll", "poll": poll });
    if quiz {
        let one = params.int("correct_option_id").map(|n| vec![n]);
        let correct = given["correct_option_ids"].as_array().map(|all| all.iter().filter_map(number).collect()).or(one).unwrap_or_default();
        if correct.is_empty() || correct.iter().any(|n| *n < 0 || *n as usize >= options.len()) {
            return Err(ApiError::bad("wrong correct option ID specified"));
        }
        out["correct_answers"] = correct.into();
        if given["explanation"].as_str().is_some_and(|e| !e.is_empty()) {
            let about = words(me, &given, "explanation", "explanation_parse_mode", "explanation_entities", "explanation")?;
            out["solution"] = about["text"].clone();
            out["solution_entities"] = about["entities"].clone();
        }
    }
    Ok(out)
}

pub fn tasks(me: &Account, given: &Value) -> Result<Vec<Value>, ApiError> {
    let given = given.as_array().filter(|t| !t.is_empty()).ok_or_else(|| ApiError::bad("the checklist has no tasks."))?;
    let task = |(i, task): (usize, &Value)| {
        let task = if task.is_object() { task.clone() } else { json!({ "text": task }) };
        let title = words(me, &task, "text", "parse_mode", "text_entities", "text of a task")?;
        Ok(json!({ "_": "todoItem", "id": number(&task["id"]).unwrap_or(i as i64 + 1), "title": title }))
    };
    given.iter().enumerate().map(task).collect()
}

pub fn todo(me: &Account, params: &Params) -> Result<Value, ApiError> {
    let given = params.whole("checklist")?.filter(Value::is_object).ok_or_else(|| ApiError::bad("checklist must be an object."))?;
    let list = tasks(me, &given["tasks"])?;
    let yes = |name: &str| truth(&given[name]).unwrap_or(false);
    let title = words(me, &given, "title", "parse_mode", "title_entities", "title of the checklist")?;
    Ok(json!({ "_": "inputMediaTodo", "todo": { "_": "todoList", "title": title, "list": list, "others_can_append": yes("others_can_add_tasks"), "others_can_complete": yes("others_can_mark_tasks_as_done") } }))
}

pub async fn send(me: &Rc<Account>, params: &Params, kind: &str) -> Result<Value, ApiError> {
    let chat = chat(me, params)?;
    me.find_chat(chat).await?;
    let mut ask = json!({});
    ask["media"] = match kind {
        "location" => place(params)?,
        "venue" => venue(params)?,
        "contact" => contact(params)?,
        "dice" => json!({ "_": "inputMediaDice", "emoticon": params.text("emoji").unwrap_or_else(|| "🎲".into()) }),
        "checklist" => todo(me, params)?,
        "paid_media" => return media::paid(me, params, chat).await,
        _ => {
            let entities = params.whole("description_entities")?.unwrap_or(Value::Null);
            let (about, spans) = formatted(params.whole_text("description").unwrap_or_default(), &params.text("description_parse_mode").unwrap_or_default(), &entities)?;
            ask["message"] = about.into();
            if !spans.is_empty() {
                ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
            }
            poll(me, params)?
        }
    };
    sent(me, params, ask, kind).await
}
