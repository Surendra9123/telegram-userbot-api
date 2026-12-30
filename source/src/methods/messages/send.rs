// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::history::one_message;
use super::{markup, rich};
use crate::accounts::{Account, ApiError};
use crate::constants::methods::SEND_LIMIT;
use crate::constants::names::{BUSINESS_UPDATE, EPHEMERAL_PARAMS, SCHEDULED_UPDATE};
use crate::constants::texts::NO_SUCH_REPLY;
use crate::methods::bots::business;
use crate::methods::errors::{friendly, unknown_number};
use crate::methods::params::{target_of, Params};
use crate::schema::encode::{number, truth};
use crate::shapes::gift::price;
use crate::text::{self, html, markdown, Span};
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

pub fn formatted(words: String, mode: &str, entities: &Value) -> Result<(String, Vec<Span>), ApiError> {
    let parsed = match mode.to_ascii_lowercase().as_str() {
        "" => Ok((words, text::given(entities))),
        "html" => html::html(&words),
        "markdown" => markdown::markdown(&words),
        "markdownv2" => markdown::markdown_v2(&words),
        _ => return Err(ApiError::bad("unsupported parse_mode")),
    };
    parsed.map(text::trim).map_err(|e| ApiError::bad(format!("can't parse entities: {e}")))
}

pub fn reply_to(me: &Account, params: &Params) -> Result<(Option<Value>, bool), ApiError> {
    let given = params.whole("reply_parameters")?.unwrap_or(Value::Null);
    let thread = params.int("message_thread_id");
    let id = number(&given["message_id"]).or(params.int("reply_to_message_id"));
    let optional = truth(&given["allow_sending_without_reply"]).unwrap_or(false) || params.flag("allow_sending_without_reply");
    let topic = params.int("direct_messages_topic_id");
    if let Some(id) = number(&given["ephemeral_message_id"]) {
        return Ok((Some(json!({ "_": "inputReplyToEphemeralMessage", "id": id })), optional));
    }
    if let Some(id) = number(&given["story_id"]) {
        let chat = if given["chat_id"].is_null() { params.get("chat_id").cloned() } else { Some(given["chat_id"].clone()) };
        return Ok((Some(json!({ "_": "inputReplyToStory", "peer": chat, "story_id": id })), optional));
    }
    let Some(first) = id.or(thread) else {
        return Ok((topic.map(|topic| json!({ "_": "inputReplyToMonoForum", "monoforum_peer_id": topic })), optional));
    };
    let mut out = json!({ "_": "inputReplyToMessage", "reply_to_msg_id": first });
    if let Some(topic) = topic {
        out["monoforum_peer_id"] = topic.into();
    }
    if let Some(task) = number(&given["checklist_task_id"]) {
        out["todo_item_id"] = task.into();
    }
    if given["poll_option_id"].is_string() {
        out["poll_option"] = given["poll_option_id"].clone();
    }
    if let Some(top) = thread.filter(|_| id.is_some()) {
        out["top_msg_id"] = top.into();
    }
    if !given["chat_id"].is_null() {
        out["reply_to_peer_id"] = given["chat_id"].clone();
    }
    if let Some(quote) = given["quote"].as_str().filter(|q| !q.is_empty()) {
        let (words, spans) = formatted(quote.to_string(), given["quote_parse_mode"].as_str().unwrap_or(""), &given["quote_entities"])?;
        out["quote_text"] = words.into();
        if !spans.is_empty() {
            out["quote_entities"] = text::to_telegram(&spans, &me.peers.borrow());
        }
        if let Some(position) = number(&given["quote_position"]) {
            out["quote_offset"] = position.into();
        }
    }
    if given["quote_rich_texts"].is_array() {
        out["quote_rich"] = rich::quote(me, &given["quote_rich_texts"])?.into();
    }
    Ok((Some(out), optional))
}

pub fn chat<'a>(me: &Account, params: &'a Params) -> Result<&'a Value, ApiError> {
    markup::markup(me, params)?;
    match params.get("chat_id") {
        Some(chat) => Ok(chat),
        None if params.get(EPHEMERAL_PARAMS).is_some() => Ok(&Value::Null),
        None => Err(ApiError::bad("chat_id is empty")),
    }
}

fn first_link(words: &str, spans: &[Span]) -> Option<String> {
    let link = |s: &&Span| s.kind == "text_link" && s.arg.starts_with("http");
    let written = ["https://", "http://"].iter().filter_map(|start| words.find(start)).min();
    match (spans.iter().find(link), written) {
        (Some(span), _) if written.is_none_or(|at| utils::utf16_len(&words[..at]) as i64 > span.at) => Some(span.arg.clone()),
        (_, Some(at)) => words[at..].split_whitespace().next().map(|url| url.trim_end_matches(['.', ',', ')', '!', '?', ';', ':', '"', '\'']).to_string()),
        _ => None,
    }
}

pub fn words(me: &Account, params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    let entities = params.whole("entities")?.unwrap_or(Value::Null);
    let given = params.whole_text("text").unwrap_or_default();
    let (words, spans) = formatted(given, &params.text("parse_mode").unwrap_or_default(), &entities)?;
    preview(params, &words, &spans, ask)?;
    if words.is_empty() && !ask["media"].is_object() {
        return Err(ApiError::bad("message text is empty"));
    }
    ask["message"] = words.into();
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    Ok(())
}

pub fn preview(params: &Params, words: &str, spans: &[Span], ask: &mut Value) -> Result<(), ApiError> {
    let given = params.whole("link_preview_options")?.unwrap_or(Value::Null);
    let set = |name: &str| truth(&given[name]).unwrap_or(false);
    if set("show_above_text") || params.flag("show_caption_above_media") {
        ask["invert_media"] = true.into();
    }
    if set("is_disabled") || params.flag("disable_web_page_preview") {
        ask["no_webpage"] = true.into();
        return Ok(());
    }
    let (small, large) = (set("prefer_small_media"), set("prefer_large_media"));
    let url = given["url"].as_str().filter(|u| !u.trim().is_empty()).map(str::to_string);
    if url.is_none() && !small && !large {
        return Ok(());
    }
    if let Some(url) = url.or_else(|| first_link(words, spans)) {
        ask["media"] = json!({ "_": "inputMediaWebPage", "url": url, "force_small_media": small, "force_large_media": large && !small, "optional": true });
    }
    Ok(())
}

pub fn flags(params: &Params, ask: &mut Value) {
    for (name, on) in [("silent", params.flag("disable_notification")), ("noforwards", params.flag("protect_content")), ("allow_paid_floodskip", params.flag("allow_paid_broadcast"))] {
        if on {
            ask[name] = true.into();
        }
    }
    for (name, there) in [("message_effect_id", "effect"), ("schedule_date", "schedule_date"), ("paid_message_star_count", "allow_paid_stars"), ("repeat_period", "schedule_repeat_period")] {
        if let Some(n) = params.int(name).filter(|n| *n != 0) {
            ask[there] = n.into();
        }
    }
}

pub fn offer(params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    if let Some(given) = params.whole("suggested_post_parameters")? {
        let mut out = json!({ "_": "suggestedPost" });
        if given["price"].is_object() {
            out["price"] = price(&given["price"])?;
        }
        if let Some(date) = number(&given["send_date"]).filter(|n| *n > 0) {
            out["schedule_date"] = date.into();
        }
        ask["suggested_post"] = out;
    }
    Ok(())
}

async fn for_one(me: &Rc<Account>, about: &Value, ask: &Value, limit: f64) -> Result<Value, ApiError> {
    let mut out = json!({ "random_id": ask["random_id"], "message": ask["message"].as_str().unwrap_or("") });
    let query = number(&about["callback_query_id"]);
    let receiver = match &about["receiver_user_id"] {
        Value::Null if query.is_some() => me.inbox.borrow().memory.asked_by.get(&query.unwrap_or(0)).copied().map(Value::from).ok_or_else(|| ApiError::bad("receiver_user_id is empty"))?,
        Value::Null => return Err(ApiError::bad("receiver_user_id or callback_query_id is needed.")),
        who => target_of(me, who).await?.into(),
    };
    out["receiver_id"] = receiver;
    for name in ["peer", "entities", "media", "reply_markup", "rich_message", "reply_to", "invert_media", "noforwards"] {
        if !ask[name].is_null() {
            out[name] = ask[name].clone();
        }
    }
    if let Some(query) = query {
        out["query_id"] = query.into();
    }
    if truth(&about["replace_callback_query_message"]) == Some(true) {
        out["anchor"] = true.into();
    }
    me.call_within("ephemeral.sendMessage", &out, limit).await
}

pub async fn check_reply(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<(), ApiError> {
    let given = params.whole("reply_parameters")?.unwrap_or(Value::Null);
    let Some(id) = number(&given["message_id"]).or(params.int("reply_to_message_id")) else { return Ok(()) };
    if truth(&given["allow_sending_without_reply"]).unwrap_or(false) || params.flag("allow_sending_without_reply") {
        return Ok(());
    }
    if business::here().is_some() || chat.is_null() {
        return Ok(());
    }
    let place = if given["chat_id"].is_null() { chat } else { &given["chat_id"] };
    me.find_chat(place).await?;
    let place = me.peers.borrow().id_of(place).map_err(|_| ApiError::bad("chat not found"))?;
    if me.inbox.borrow().recent.knows(place, id) {
        return Ok(());
    }
    match one_message(me, place, id).await {
        Ok(None) => Err(ApiError::bad("message to be replied not found")),
        _ => Ok(()),
    }
}

pub async fn deliver(me: &Rc<Account>, params: &Params, method: &str, ask: &mut Value, limit: f64) -> Result<Value, ApiError> {
    if method != "messages.sendMultiMedia" {
        markup::put(me, params, ask)?;
        offer(params, ask)?;
    }
    let (reply, optional) = reply_to(me, params)?;
    if let Some(reply) = reply {
        check_reply(me, params, &ask["peer"]).await?;
        ask["reply_to"] = reply;
    }
    if let Some(about) = params.whole(EPHEMERAL_PARAMS)? {
        return for_one(me, &about, ask, limit).await;
    }
    let mut answer = me.call_within(method, ask, limit).await;
    if optional && answer.as_ref().is_err_and(|e| NO_SUCH_REPLY.iter().any(|n| e.text.ends_with(n))) {
        if let Some(ask) = ask.as_object_mut() {
            ask.remove("reply_to");
        }
        answer = me.call_within(method, ask, limit).await;
    }
    answer
}

pub async fn message(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = chat(me, params)?;
    let random_id = utils::random_id();
    let mut ask = json!({ "peer": chat, "random_id": random_id });
    words(me, params, &mut ask)?;
    flags(params, &mut ask);
    let method = if ask["media"].is_object() { "messages.sendMedia" } else { "messages.sendMessage" };
    let answer = deliver(me, params, method, &mut ask, SEND_LIMIT).await.map_err(|e| friendly(e, "text"))?;
    let found = if answer["_"] == "updateShortSentMessage" { short(me, chat, &ask, &answer) } else { message_of(me, &answer, random_id) };
    found.ok_or_else(unknown_number)
}

fn short(me: &Account, chat: &Value, ask: &Value, answer: &Value) -> Option<Value> {
    let id = me.peers.borrow().id_of(chat).ok()?;
    let peer = if id > 0 { json!({ "_": "peerUser", "user_id": id }) } else { json!({ "_": "peerChat", "chat_id": -id }) };
    let mut whole = answer.clone();
    whole["_"] = "message".into();
    whole["out"] = true.into();
    whole["from_id"] = json!({ "_": "peerUser", "user_id": me.id });
    whole["peer_id"] = peer;
    whole["message"] = ask["message"].clone();
    if ask["reply_markup"]["_"] == "replyInlineMarkup" {
        whole["reply_markup"] = ask["reply_markup"].clone();
    }
    if ask["reply_to"].is_object() {
        let mut header = ask["reply_to"].clone();
        header["_"] = "messageReplyHeader".into();
        header["quote"] = header["quote_text"].is_string().into();
        whole["reply_to"] = header;
    }
    me.message(&whole)
}

pub fn messages_of(me: &Account, answer: &Value, ids: &[i64]) -> Vec<Value> {
    let of_business = answer["updates"].as_array().into_iter().flatten().filter(|u| u["_"] == BUSINESS_UPDATE);
    let all: Vec<Value> = of_business.filter_map(|u| me.of_business(u)).collect();
    if all.is_empty() { ids.iter().filter_map(|id| message_of(me, answer, *id)).collect() } else { all }
}

pub fn message_of(me: &Account, answer: &Value, random_id: i64) -> Option<Value> {
    let all = answer["updates"].as_array()?;
    if let Some(found) = all.iter().find(|u| u["_"] == BUSINESS_UPDATE) {
        return me.of_business(found);
    }
    if let Some(found) = all.iter().find(|u| u["_"] == "updateNewEphemeralMessage") {
        return me.ephemeral(&found["message"]);
    }
    let id = all.iter().find(|u| u["_"] == "updateMessageID" && u["random_id"] == random_id).map(|u| &u["id"]);
    let new = |u: &&Value| ["updateNewMessage", "updateNewChannelMessage", SCHEDULED_UPDATE].iter().any(|n| u["_"] == *n);
    let found = all.iter().filter(new).find(|u| id.is_none_or(|id| u["message"]["id"] == *id))?;
    if found["_"] == SCHEDULED_UPDATE { me.scheduled(&found["message"]) } else { me.message(&found["message"]) }
}
