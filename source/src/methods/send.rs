// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::text::{self, Span};
use super::{one_message, Params};
use crate::accounts::{Account, ApiError};
use crate::schema::encode::{number, truth};
use crate::util;
use serde_json::{json, Value};
use std::rc::Rc;

const LIMIT: f64 = 30.0;
const SCHEDULED: &str = "updateNewScheduledMessage";
pub(super) const NO_REPLY: [&str; 3] = ["REPLY_MESSAGE_ID_INVALID", "MESSAGE_ID_INVALID", "REPLY_TO_INVALID"];

pub fn formatted(words: String, mode: &str, entities: &Value) -> Result<(String, Vec<Span>), ApiError> {
    let parsed = match mode.to_ascii_lowercase().as_str() {
        "" => Ok((words, text::given(entities))),
        "html" => text::html(&words),
        "markdown" => text::markdown(&words),
        "markdownv2" => text::markdown_v2(&words),
        _ => return Err(ApiError::bad("unsupported parse_mode")),
    };
    parsed.map(text::trim).map_err(|e| ApiError::bad(format!("can't parse entities: {e}")))
}

pub(super) fn reply_to(me: &Account, params: &Params) -> Result<(Option<Value>, bool), ApiError> {
    let given = params.whole("reply_parameters")?.unwrap_or(Value::Null);
    let thread = params.int("message_thread_id");
    let id = number(&given["message_id"]).or(params.int("reply_to_message_id"));
    let optional = truth(&given["allow_sending_without_reply"]).unwrap_or(false) || params.flag("allow_sending_without_reply");
    let Some(first) = id.or(thread) else { return Ok((None, optional)) };
    let mut out = json!({ "_": "inputReplyToMessage", "reply_to_msg_id": first });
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
    Ok((Some(out), optional))
}

pub fn chat(params: &Params) -> Result<&Value, ApiError> {
    if params.get("reply_markup").is_some() {
        return Err(ApiError::bad("reply_markup is not possible, only bots can send buttons"));
    }
    params.get("chat_id").ok_or_else(|| ApiError::bad("chat_id is empty"))
}

fn first_link(words: &str, spans: &[Span]) -> Option<String> {
    let link = |s: &&Span| s.kind == "text_link" && s.arg.starts_with("http");
    let written = ["https://", "http://"].iter().filter_map(|start| words.find(start)).min();
    match (spans.iter().find(link), written) {
        (Some(span), _) if written.is_none_or(|at| util::utf16_len(&words[..at]) as i64 > span.at) => Some(span.arg.clone()),
        (_, Some(at)) => words[at..].split_whitespace().next().map(|url| url.trim_end_matches(['.', ',', ')', '!', '?', ';', ':', '"', '\'']).to_string()),
        _ => None,
    }
}

pub(super) fn preview(params: &Params, words: &str, spans: &[Span], ask: &mut Value) -> Result<(), ApiError> {
    let given = params.whole("link_preview_options")?.unwrap_or(Value::Null);
    let set = |name: &str| truth(&given[name]).unwrap_or(false);
    if set("show_above_text") {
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
    for (name, on) in [("silent", params.flag("disable_notification")), ("noforwards", params.flag("protect_content"))] {
        if on {
            ask[name] = true.into();
        }
    }
    for (name, there) in [("message_effect_id", "effect"), ("schedule_date", "schedule_date")] {
        if let Some(n) = params.int(name).filter(|n| *n != 0) {
            ask[there] = n.into();
        }
    }
}

pub(super) async fn check_reply(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<(), ApiError> {
    let given = params.whole("reply_parameters")?.unwrap_or(Value::Null);
    let Some(id) = number(&given["message_id"]).or(params.int("reply_to_message_id")) else { return Ok(()) };
    if truth(&given["allow_sending_without_reply"]).unwrap_or(false) || params.flag("allow_sending_without_reply") {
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
    let (reply, optional) = reply_to(me, params)?;
    if let Some(reply) = reply {
        check_reply(me, params, &ask["peer"]).await?;
        ask["reply_to"] = reply;
    }
    let mut answer = me.call_within(method, ask, limit).await;
    if optional && answer.as_ref().is_err_and(|e| NO_REPLY.iter().any(|n| e.text.ends_with(n))) {
        if let Some(ask) = ask.as_object_mut() {
            ask.remove("reply_to");
        }
        answer = me.call_within(method, ask, limit).await;
    }
    answer
}

pub fn unknown_number() -> ApiError {
    ApiError::new(500, "Internal Server Error: the message was sent, but Telegram did not describe it")
}

pub async fn message(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = chat(params)?;
    let entities = params.whole("entities")?.unwrap_or(Value::Null);
    let words = params.whole_text("text").ok_or_else(|| ApiError::bad("message text is empty"))?;
    let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
    if words.is_empty() {
        return Err(ApiError::bad("message text is empty"));
    }
    let random_id = util::random_id();
    let mut ask = json!({ "peer": chat, "message": words, "random_id": random_id });
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    preview(params, &ask["message"].as_str().unwrap_or("").to_string(), &spans, &mut ask)?;
    flags(params, &mut ask);
    let method = if ask["media"].is_object() { "messages.sendMedia" } else { "messages.sendMessage" };
    let answer = deliver(me, params, method, &mut ask, LIMIT).await.map_err(|e| friendly(e, "text"))?;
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
    if ask["reply_to"].is_object() {
        let mut header = ask["reply_to"].clone();
        header["_"] = "messageReplyHeader".into();
        header["quote"] = header["quote_text"].is_string().into();
        whole["reply_to"] = header;
    }
    me.message(&whole)
}

pub fn plainly(e: ApiError, what: &str) -> ApiError {
    let name = e.text.rsplit(": ").next().unwrap_or("");
    let text = match name {
        "MESSAGE_ID_INVALID" | "MSG_ID_INVALID" | "MESSAGE_IDS_EMPTY" | "MESSAGE_NOT_FOUND" if what.is_empty() => "message not found".to_string(),
        "MESSAGE_ID_INVALID" | "MSG_ID_INVALID" | "MESSAGE_IDS_EMPTY" | "MESSAGE_NOT_FOUND" => format!("message to {what} not found"),
        "MESSAGE_NOT_MODIFIED" => "message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message".into(),
        "MESSAGE_AUTHOR_REQUIRED" | "MESSAGE_EDIT_TIME_EXPIRED" => "message can't be edited".into(),
        "MESSAGE_DELETE_FORBIDDEN" => "message can't be deleted".into(),
        "CHAT_FORWARDS_RESTRICTED" => format!("message can't be {}", if what == "copy" { "copied" } else { "forwarded" }),
        "CHAT_ADMIN_REQUIRED" | "RIGHT_FORBIDDEN" | "CHAT_WRITE_FORBIDDEN" => "not enough rights".into(),
        "USER_ADMIN_INVALID" => "user is an administrator of the chat".into(),
        "USER_NOT_PARTICIPANT" => "user is not a member of the chat".into(),
        "USER_ID_INVALID" | "PARTICIPANT_ID_INVALID" | "USER_INVALID" => "user not found".into(),
        "CHAT_ABOUT_NOT_MODIFIED" => "chat description is not modified".into(),
        "INVITE_HASH_EMPTY" | "INVITE_HASH_INVALID" | "INVITE_HASH_EXPIRED" => "the invite link is wrong or has expired".into(),
        _ => return friendly(e, "text"),
    };
    ApiError::bad(text)
}

pub fn unchanged(result: Result<Value, ApiError>) -> Result<Value, ApiError> {
    match result {
        Err(e) if e.text.ends_with("_NOT_MODIFIED") => Ok(true.into()),
        other => other,
    }
}

pub fn message_of(me: &Account, answer: &Value, random_id: i64) -> Option<Value> {
    let all = answer["updates"].as_array()?;
    let id = all.iter().find(|u| u["_"] == "updateMessageID" && u["random_id"] == random_id).map(|u| &u["id"]);
    let new = |u: &&Value| ["updateNewMessage", "updateNewChannelMessage", SCHEDULED].iter().any(|n| u["_"] == *n);
    let found = all.iter().filter(new).find(|u| id.is_none_or(|id| u["message"]["id"] == *id))?;
    if found["_"] == SCHEDULED { me.scheduled(&found["message"]) } else { me.message(&found["message"]) }
}

pub fn friendly(e: ApiError, what: &str) -> ApiError {
    let name = e.text.rsplit(": ").next().unwrap_or("");
    let rights = |what: &str| format!("not enough rights to send {} to the chat", if what == "text" { "text messages".to_string() } else { format!("{}s", what.replace('_', " ")) });
    let (code, text) = match name {
        "PEER_ID_INVALID" | "CHAT_ID_INVALID" | "CHANNEL_INVALID" | "USERNAME_INVALID" | "USERNAME_NOT_OCCUPIED" => (400, "chat not found".to_string()),
        "MESSAGE_EMPTY" => (400, "message text is empty".into()),
        "MESSAGE_TOO_LONG" => (400, "message is too long".into()),
        "MEDIA_CAPTION_TOO_LONG" => (400, "message caption is too long".into()),
        "MEDIA_GROUPED_INVALID" => (400, "can't use the media of the specified type in the album".into()),
        "CHAT_WRITE_FORBIDDEN" | "CHAT_SEND_PLAIN_FORBIDDEN" | "CHAT_ADMIN_REQUIRED" => (400, rights(what)),
        name if name.starts_with("CHAT_SEND_") && name.ends_with("_FORBIDDEN") => (400, rights(what)),
        "USER_IS_BLOCKED" | "YOU_BLOCKED_USER" => (403, "the user is blocked or has blocked this account".into()),
        "INPUT_USER_DEACTIVATED" => (403, "user is deactivated".into()),
        "CHANNEL_PRIVATE" => (403, "this account is not a member of the chat".into()),
        "RANDOM_ID_DUPLICATE" => return ApiError::new(500, "Internal Server Error: the message was sent, but its number is unknown because the connection was lost"),
        name if NO_REPLY.contains(&name) => (400, "message to be replied not found".into()),
        _ => return e,
    };
    if code == 403 { ApiError::new(403, format!("Forbidden: {text}")) } else { ApiError::bad(text) }
}
