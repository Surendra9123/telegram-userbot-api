// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::describe;
use super::edit::reactions_in;
use super::members::{member, permissions};
use super::send::plainly;
use super::{chats_in, links, repeat, set, target, Params};
use crate::accounts::peers::CHANNEL_BASE;
use crate::accounts::{Account, ApiError};
use crate::engine::pause;
use crate::schema::encode::number;
use serde_json::{json, Value};
use std::rc::Rc;

const MOST: i64 = 100;
const PAUSE: f64 = 1.0;
const TRIES: usize = 30;

const OPTIONS: [(&str, &str); 6] = [
    ("is_forum", "channels.toggleForum"),
    ("join_by_request", "channels.toggleJoinRequest"),
    ("join_to_send_messages", "channels.toggleJoinToSend"),
    ("has_visible_history", "channels.togglePreHistoryHidden"),
    ("has_hidden_members", "channels.toggleParticipantsHidden"),
    ("has_aggressive_anti_spam_enabled", "channels.toggleAntiSpam"),
];

const EVENTS: [(&str, &str); 20] = [
    ("join", "join"),
    ("leave", "leave"),
    ("invite", "invite"),
    ("ban", "ban"),
    ("unban", "unban"),
    ("restrict", "kick"),
    ("unrestrict", "unkick"),
    ("promote", "promote"),
    ("demote", "demote"),
    ("info", "info"),
    ("settings", "settings"),
    ("pin", "pinned"),
    ("edit", "edit"),
    ("delete", "delete"),
    ("video_chat", "group_call"),
    ("invite_link", "invites"),
    ("send", "send"),
    ("topic", "forums"),
    ("subscription", "sub_extend"),
    ("tag", "edit_rank"),
];

pub async fn options(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let mut any = false;
    for (name, method) in OPTIONS.iter().filter(|o| params.get(o.0).is_some()) {
        let on = params.flag(name) != (*name == "has_visible_history");
        let mut ask = json!({ "channel": chat, "enabled": on });
        if *name == "is_forum" {
            ask["tabs"] = params.flag("has_topic_tabs").into();
            ask["sidebar"] = false.into();
        }
        set(me, method, ask).await?;
        any = true;
    }
    if params.get("show_signatures").is_some() || params.get("show_profiles").is_some() {
        let ask = json!({ "channel": chat, "signatures_enabled": params.flag("show_signatures") || params.flag("show_profiles"), "profiles_enabled": params.flag("show_profiles") });
        set(me, "channels.toggleSignatures", ask).await?;
        any = true;
    }
    if any { Ok(true.into()) } else { Err(ApiError::bad("no option was given")) }
}

pub async fn available_reactions(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = match params.text("available_reactions") {
        Some(all) if all == "all" => Value::Null,
        _ => params.whole("available_reactions")?.unwrap_or(Value::Null),
    };
    let which = match wanted.as_array().map(Vec::len) {
        None => json!({ "_": "chatReactionsAll", "allow_custom": params.flag("allow_custom_emoji") }),
        Some(0) => json!({ "_": "chatReactionsNone" }),
        Some(_) => json!({ "_": "chatReactionsSome", "reactions": reactions_in(&wanted)? }),
    };
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "available_reactions": which });
    if let Some(most) = params.int("max_reaction_count") {
        ask["reactions_limit"] = most.into();
    }
    set(me, "messages.setChatAvailableReactions", ask).await
}

pub async fn discussion_group(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let group = if params.get("linked_chat_id").is_some() { target(me, params, "linked_chat_id").await?.into() } else { json!({ "_": "inputChannelEmpty" }) };
    set(me, "channels.setDiscussionGroup", json!({ "broadcast": target(me, params, "chat_id").await?, "group": group })).await
}

pub async fn online_count(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = me.call("messages.getOnlines", &json!({ "peer": target(me, params, "chat_id").await? })).await.map_err(|e| plainly(e, ""))?;
    Ok(answer["onlines"].clone())
}

pub async fn forget_member(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "channel": target(me, params, "chat_id").await?, "participant": super::person(me, params, "user_id").await? });
    repeat(me, "channels.deleteParticipantHistory", ask).await
}

fn event_name(action: &str) -> String {
    let short = action.trim_start_matches("channelAdminLogEventAction");
    short.chars().fold(String::new(), |mut out, c| {
        if c.is_ascii_uppercase() && !out.is_empty() && !out.ends_with(|last: char| last.is_ascii_uppercase()) {
            out.push('_');
        }
        out.push(c);
        out
    }).to_ascii_lowercase()
}

fn event_part(me: &Account, chat: i64, value: &Value) -> Option<(&'static str, Value)> {
    let kind = value["_"].as_str().unwrap_or("");
    Some(match kind {
        "" if value.is_null() || value.is_object() || value.is_array() && !value[0].is_string() => return None,
        "" => ("value", value.clone()),
        "message" | "messageService" => ("message", me.message(value)?),
        "chatInviteExported" => ("invite_link", links::shown(value, &me.peers.borrow())),
        "chatBannedRights" => ("permissions", permissions(value).into()),
        "forumTopic" => ("topic", json!({ "message_thread_id": value["id"], "name": value["title"] })),
        "photo" => ("photo", describe::photo(value, crate::files::id::Place { account: me.id, chat, ..Default::default() })),
        "inputStickerSetShortName" => ("sticker_set_name", value["short_name"].clone()),
        "inputStickerSetEmpty" => ("sticker_set_name", "".into()),
        "chatReactionsAll" => ("available_reactions", "all".into()),
        "chatReactionsNone" => ("available_reactions", json!([])),
        "chatReactionsSome" => ("available_reactions", value["reactions"].as_array().into_iter().flatten().map(describe::reaction).collect()),
        kind if kind.starts_with("channelParticipant") => ("member", member(value, &me.peers.borrow(), chat)?),
        _ => return None,
    })
}

fn event(me: &Account, chat: i64, found: &Value) -> Value {
    let user = |id: &Value| me.peers.borrow().user(id.as_i64().unwrap_or(0));
    let mut out = json!({ "event_id": found["id"].to_string(), "date": found["date"], "user": user(&found["user_id"]), "type": event_name(found["action"]["_"].as_str().unwrap_or("")) });
    for (name, value) in found["action"].as_object().into_iter().flatten().filter(|(name, _)| *name != "_") {
        let time = if name.starts_with("prev_") { "old_" } else if name.starts_with("new_") { "new_" } else { "" };
        match name.as_str() {
            "user_id" => out["member"] = json!({ "user": user(value) }),
            "approved_by" => out["approved_by"] = user(value),
            "prev_value" | "new_value" if out["type"] == "change_linked_chat" => out[format!("{time}linked_chat_id")] = value.as_i64().filter(|id| *id != 0).map(|id| -CHANNEL_BASE - id).into(),
            _ => if let Some((what, shown)) = event_part(me, chat, value) {
                let what = if what == "value" && time.is_empty() { name.as_str() } else { what };
                out[format!("{time}{what}")] = shown;
            }
        }
    }
    out
}

pub async fn events(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let before = params.get("offset").and_then(number).unwrap_or(0);
    let mut ask = json!({ "channel": chat, "q": params.text("query").unwrap_or_default(), "max_id": before, "min_id": 0, "limit": params.limit(MOST) });
    if let Some(Value::Array(wanted)) = params.whole("event_types")? {
        let mut filter = json!({ "_": "channelAdminLogEventsFilter" });
        for name in &wanted {
            let found = EVENTS.iter().find(|e| *name == e.0);
            let found = found.ok_or_else(|| ApiError::bad(format!("event_types must be of: {}", EVENTS.map(|e| e.0).join(", "))))?;
            filter[found.1] = true.into();
        }
        ask["events_filter"] = filter;
    }
    let admins = chats_in(me, params, "user_ids").await?;
    if !admins.is_empty() {
        ask["admins"] = admins.into();
    }
    let answer = me.call("channels.getAdminLog", &ask).await.map_err(|e| plainly(e, ""))?;
    let all: Vec<Value> = answer["events"].as_array().into_iter().flatten().map(|one| event(me, chat, one)).collect();
    let mut out = json!({ "events": all });
    if let Some(last) = all.last() {
        out["next_offset"] = last["event_id"].clone();
    }
    Ok(out)
}

pub async fn transcribe(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()? });
    let mut tries = 0;
    loop {
        let answer = me.call("messages.transcribeAudio", &ask).await.map_err(|e| match e.text.rsplit(": ").next() {
            Some("PREMIUM_ACCOUNT_REQUIRED") => ApiError::bad("only accounts with Telegram Premium can use this method"),
            Some("TRANSCRIPTION_FAILED") => ApiError::bad("Telegram cannot understand the recording"),
            _ => plainly(e, ""),
        })?;
        tries += 1;
        if answer["pending"] != true || tries >= TRIES {
            return Ok(json!({ "text": answer["text"], "is_final": answer["pending"] != true }));
        }
        pause(PAUSE).await;
    }
}

pub async fn add_tasks(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let list = super::other::tasks(me, &params.whole("tasks")?.unwrap_or(Value::Null))?;
    set(me, "messages.appendTodoList", json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()?, "list": list })).await
}

pub async fn mark_tasks(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ids = |name: &str| if params.get(name).is_some() { params.ids(name) } else { Ok(Vec::new()) };
    let (done, open) = (ids("done_task_ids")?, ids("open_task_ids")?);
    if done.is_empty() && open.is_empty() {
        return Err(ApiError::bad("done_task_ids or open_task_ids is needed"));
    }
    set(me, "messages.toggleTodoCompleted", json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()?, "completed": done, "incompleted": open })).await
}
