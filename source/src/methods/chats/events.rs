// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::invites;
use super::members::{member, permissions};
use crate::accounts::peers::CHANNEL_BASE;
use crate::accounts::{Account, ApiError};
use crate::methods::errors::plainly;
use crate::methods::params::{chats_in, target, Params};
use crate::schema::encode::number;
use crate::shapes::{self, file};
use serde_json::{json, Value};
use std::rc::Rc;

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

const MOST: i64 = 100;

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
        "chatInviteExported" => ("invite_link", invites::shown(value, &me.peers.borrow())),
        "chatBannedRights" => ("permissions", permissions(value).into()),
        "forumTopic" => ("topic", json!({ "message_thread_id": value["id"], "name": value["title"] })),
        "photo" => ("photo", file::photo(value, crate::files::id::Place { account: me.id, chat, ..Default::default() })),
        "inputStickerSetShortName" => ("sticker_set_name", value["short_name"].clone()),
        "inputStickerSetEmpty" => ("sticker_set_name", "".into()),
        "chatReactionsAll" => ("available_reactions", "all".into()),
        "chatReactionsNone" => ("available_reactions", json!([])),
        "chatReactionsSome" => ("available_reactions", value["reactions"].as_array().into_iter().flatten().map(shapes::reaction).collect()),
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
