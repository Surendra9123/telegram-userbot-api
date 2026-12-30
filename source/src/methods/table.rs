// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::errors::{of_username, plainly, unchanged};
use super::feed::peer_of;
use super::messages::media;
use super::money::gifts::owned;
use super::messages::send::formatted;
use super::params::{chats_in, person, target, Params};
use crate::accounts::peers::{chat_id_of, Peers};
use crate::accounts::{Account, ApiError};
use crate::files::id::{FileId, Place};
use crate::files::{is_old, reference};
use crate::schema::decode::base64_of;
use crate::shapes::file;
use crate::shapes::gift::price;
use crate::text::{self, from_telegram};
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

const POINTS: [&str; 4] = ["forehead", "eyes", "mouth", "chin"];
const MOST_FILES: usize = 100;
const TABS: [&str; 8] = ["posts", "gifts", "media", "files", "music", "voice", "links", "gifs"];

pub type Shape = fn(&Rc<Account>, &Value) -> Value;
pub struct Row(pub &'static str, pub &'static str, pub &'static str, pub Shape);

pub async fn run(me: &Rc<Account>, rows: &[Row], method: &str, params: &Params) -> Result<Option<Value>, ApiError> {
    match rows.iter().find(|r| r.0 == method) {
        Some(row) => ask(me, row, params).await.map(Some),
        None => Ok(None),
    }
}

async fn ask(me: &Rc<Account>, row: &Row, params: &Params) -> Result<Value, ApiError> {
    let (mut given, mut method, mut known) = (json!({}), row.1, Vec::new());
    for field in row.2.split_whitespace() {
        if let Some((there, fixed)) = field.split_once("==") {
            given[there] = match fixed {
                "\"random\"" => utils::random_id().into(),
                other => serde_json::from_str(other).unwrap_or(Value::Null),
            };
            continue;
        }
        let (field, usual) = field.split_once('=').map_or((field, None), |(field, usual)| (field, Some(usual)));
        let (names, kind) = field.trim_start_matches('?').split_once(':').unwrap_or((field, "text"));
        let (name, there) = names.split_once('>').unwrap_or((names, names));
        if params.get(name).is_none() {
            match usual {
                Some(usual) => given[there] = serde_json::from_str(usual).unwrap_or(Value::Null),
                None if field.starts_with('?') => {}
                None => return Err(ApiError::bad(format!("{name} is empty"))),
            }
            continue;
        }
        if kind == "pick" {
            let (yes, no) = method.split_once('|').unwrap_or((method, method));
            method = if params.flag(name) { yes } else { no };
            continue;
        }
        given[there] = read(me, params, name, kind, &mut known).await?;
    }
    let mut answer = me.call(method, &given).await;
    if !known.is_empty() && answer.as_ref().is_err_and(|e| is_old(&e.text)) {
        media::renewed(me, &mut given, &known).await?;
        answer = me.call(method, &given).await;
    }
    unchanged(answer).map(|a| row.3(me, &a)).map_err(|e| if given["username"].is_string() { of_username(e) } else { plainly(e, "") })
}

pub fn text_of(me: &Account, params: &Params, name: &str, mode: &str, entities: &str) -> Result<Value, ApiError> {
    let given = params.whole(entities)?.unwrap_or(Value::Null);
    let (words, spans) = formatted(params.whole_text(name).unwrap_or_default(), &params.text(mode).unwrap_or_default(), &given)?;
    Ok(json!({ "_": "textWithEntities", "text": words, "entities": text::to_telegram(&spans, &me.peers.borrow()) }))
}

pub fn mask(given: &Value) -> Result<Value, ApiError> {
    let point = POINTS.iter().position(|p| given["point"] == *p).ok_or_else(|| ApiError::bad(format!("point of the mask position must be one of: {}", POINTS.join(", "))))?;
    Ok(json!({ "_": "maskCoords", "n": point, "x": given["x_shift"].as_f64().unwrap_or(0.0), "y": given["y_shift"].as_f64().unwrap_or(0.0), "zoom": given["scale"].as_f64().unwrap_or(1.0) }))
}

pub fn last_part(link: &str) -> &str {
    let link = link.split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
    link.rsplit(['/', '=']).next().unwrap_or("")
}

async fn read(me: &Rc<Account>, params: &Params, name: &str, kind: &str, known: &mut Vec<FileId>) -> Result<Value, ApiError> {
    let wrong = |what: &str| ApiError::bad(format!("{name} must be {what}"));
    let number = || params.int(name).ok_or_else(|| wrong("a number"));
    let object = || params.whole(name)?.filter(Value::is_object).ok_or_else(|| wrong("an object"));
    let texts = || match params.get(name) {
        Some(Value::String(one)) if !one.starts_with('[') => Ok(vec![one.clone()]),
        _ => match params.whole(name)? {
            Some(Value::Array(all)) => all.iter().map(|t| t.as_str().map(str::to_string).ok_or_else(|| wrong("a list of texts"))).collect::<Result<Vec<_>, _>>(),
            _ => Err(wrong("a list of texts")),
        },
    };
    let mut file = |id: &str| {
        let file = media::file_id(me, id)?;
        let input = file.input(&reference(me, &file));
        known.push(file);
        Ok::<_, ApiError>(input)
    };
    Ok(match kind {
        "int" => number()?.into(),
        "days" => json!({ "_": "accountDaysTTL", "days": number()? }),
        "flag" => params.flag(name).into(),
        "not" => (!params.flag(name)).into(),
        "chat" => target(me, params, name).await?.into(),
        "user" => person(me, params, name).await?.into(),
        "dialog" => json!({ "_": "inputDialogPeer", "peer": target(me, params, name).await? }),
        "chats" => chats_in(me, params, name).await?.into(),
        "users" => chats_in(me, params, name).await?.into(),
        "folder" => json!({ "_": "inputChatlistDialogFilter", "filter_id": number()? }),
        "reply" => json!({ "_": "inputReplyToMessage", "reply_to_msg_id": number()? }),
        "status" => {
            let mut out = json!({ "_": "emojiStatus", "document_id": number()? });
            if let Some(until) = params.int("emoji_status_expiration_date").filter(|n| *n > 0) {
                out["until"] = until.into();
            }
            out
        }
        "ints" => params.ids(name)?.into(),
        "texts" => texts()?.into(),
        "joined" => texts()?.concat().into(),
        "words_list" => texts()?.join(",").into(),
        "slug" => last_part(&params.needed(name)?).into(),
        "set" => json!({ "_": "inputStickerSetShortName", "short_name": last_part(&params.needed(name)?) }),
        "file" => file(&params.needed(name)?)?,
        "files" => texts()?.iter().take(MOST_FILES).map(|id| file(id)).collect::<Result<Vec<_>, _>>()?.into(),
        "words" => {
            let entities = if name == "text" && params.get("text_entities").is_none() { "entities".to_string() } else { format!("{name}_entities") };
            text_of(me, params, name, if params.get("text_parse_mode").is_some() { "text_parse_mode" } else { "parse_mode" }, &entities)?
        }
        "option" => json!({ "_": "inputPollAnswer", "text": text_of(me, params, name, "parse_mode", "option_entities")? }),
        "link" => {
            let words = text_of(me, params, name, "parse_mode", "entities")?;
            let mut out = json!({ "_": "inputBusinessChatLink", "message": words["text"], "entities": words["entities"] });
            if let Some(title) = params.whole_text("title") {
                out["title"] = title.into();
            }
            out
        }
        "tone" => json!({ "_": "inputAiComposeToneDefault", "tone": params.needed(name)? }),
        "mask" => mask(&object()?)?,
        "position" => {
            let given = object()?;
            json!({ "_": "feedPosition", "date": given["date"], "peer": peer_of(given["chat_id"].as_i64().unwrap_or(0)), "id": given["message_id"] })
        }
        "birthday" => {
            let mut out = object()?;
            out["_"] = "birthday".into();
            out
        }
        "gift" => owned(me, &params.needed(name)?).await?,
        "gifts" => {
            let mut all = Vec::new();
            for id in texts()? {
                all.push(owned(me, &id).await?);
            }
            all.into()
        }
        "price" => price(&object()?)?,
        "bytes" => base64_of(params.whole_text(name).unwrap_or_default().as_bytes()).into(),
        "tab" => {
            let given = params.needed(name)?;
            let tab = TABS.iter().find(|t| **t == given).ok_or_else(|| wrong(&format!("one of: {}", TABS.join(", "))))?;
            json!({ "_": format!("profileTab{}{}", tab[..1].to_uppercase(), &tab[1..]) })
        }
        "privacy" => match params.needed(name)?.as_str() {
            "default" => json!({ "_": "paidReactionPrivacyDefault" }),
            "anonymous" => json!({ "_": "paidReactionPrivacyAnonymous" }),
            _ => json!({ "_": "paidReactionPrivacyPeer", "peer": target(me, params, name).await? }),
        },
        _ => params.whole_text(name).ok_or_else(|| wrong("a text"))?.into(),
    })
}

pub fn done(_: &Rc<Account>, answer: &Value) -> Value {
    (answer != false).into()
}

pub fn noted(_: &Rc<Account>, _: &Value) -> Value {
    true.into()
}

pub fn listed(all: &Value, one: impl Fn(&Value) -> Value) -> Value {
    all.as_array().into_iter().flatten().map(one).collect()
}

pub fn picked(from: &Value, names: &[(&str, &str)]) -> Value {
    let mut out = json!({});
    for (name, there) in names {
        let (path, as_text) = there.strip_suffix('#').map_or((*there, false), |path| (path, true));
        let found = path.split('.').fold(from, |value, step| &value[step]);
        if !found.is_null() && found.as_str() != Some("") {
            out[*name] = if as_text { found.to_string().into() } else { found.clone() };
        }
    }
    out
}

pub fn put_yes(out: &mut Value, from: &Value, names: &[(&str, &str)]) {
    names.iter().filter(|(_, there)| from[*there] == true).for_each(|(name, _)| out[*name] = true.into());
}

pub fn words(from: &Value, peers: &Peers) -> Value {
    let mut out = json!({ "text": from["text"] });
    if from["entities"].as_array().is_some_and(|l| !l.is_empty()) {
        out["entities"] = from_telegram(&from["entities"], peers);
    }
    out
}

pub fn chat(me: &Account, peer: &Value) -> Value {
    me.peers.borrow().chat(chat_id_of(peer).unwrap_or(0))
}

pub fn messages(me: &Rc<Account>, answer: &Value) -> Value {
    let all: Vec<Value> = answer["messages"].as_array().into_iter().flatten().filter_map(|m| me.message(m)).collect();
    json!({ "total_count": answer["count"].as_i64().unwrap_or(all.len() as i64), "messages": all })
}

pub fn sent(me: &Rc<Account>, answer: &Value) -> Value {
    let answer = if answer["updates"].is_object() { &answer["updates"] } else { answer };
    let is_new = |u: &&Value| ["updateNewMessage", "updateNewChannelMessage"].iter().any(|n| u["_"] == *n);
    answer["updates"].as_array().into_iter().flatten().filter(is_new).find_map(|u| me.message(&u["message"])).unwrap_or(Value::Bool(true))
}

pub fn told(me: &Rc<Account>, params: &Params, answer: &Value) -> Value {
    if params.flag("return_message") { sent(me, answer) } else { true.into() }
}

pub fn files(me: &Rc<Account>, all: &Value, kind: &str) -> Value {
    all.as_array().into_iter().flatten().filter_map(|d| file::document(d, kind, Place { account: me.id, ..Place::default() })).collect()
}
