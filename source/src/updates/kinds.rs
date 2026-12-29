// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::push;
use crate::accounts::peers::{chat_id_of, CHANNEL_BASE};
use crate::accounts::Account;
use crate::methods::text::from_telegram;
use crate::methods::{describe, edit};
use crate::util;
use serde_json::{json, Value};
use std::collections::HashMap;

pub const CONNECTION: &str = "connection";
const FRESH: i64 = 60;
const REMEMBERED: usize = 5000;
const MOST_IN_ALBUM: usize = 10;
const ALBUM_WAIT: f64 = 0.25;

const KINDS: [(&str, &str); 32] = [
    ("updateDeleteMessages", "deleted_messages"),
    ("updateDeleteChannelMessages", "deleted_messages"),
    ("updateMessageReactions", "message_reaction_count"),
    ("updateMessageReactions", "message_reaction"),
    ("updateMessagePoll", "poll"),
    ("updateUserStatus", "user_status"),
    ("updateUserTyping", "chat_action"),
    ("updateChatUserTyping", "chat_action"),
    ("updateChannelUserTyping", "chat_action"),
    ("updateReadHistoryInbox", "messages_read"),
    ("updateReadHistoryOutbox", "messages_read"),
    ("updateReadChannelInbox", "messages_read"),
    ("updateReadChannelOutbox", "messages_read"),
    ("updateReadChannelDiscussionInbox", "messages_read"),
    ("updateReadChannelDiscussionOutbox", "messages_read"),
    ("updatePendingJoinRequests", "chat_join_request"),
    ("updateChannel", "chat_updated"),
    ("updateChat", "chat_updated"),
    ("updateStory", "story"),
    ("updateUserName", "user_updated"),
    ("updateUserPhone", "user_updated"),
    ("updateUserEmojiStatus", "user_updated"),
    ("updateUser", "user_updated"),
    ("updatePinnedMessages", "pinned_messages"),
    ("updatePinnedChannelMessages", "pinned_messages"),
    ("updateDraftMessage", "draft_message"),
    ("updatePhoneCall", "call"),
    ("updateGroupCall", "video_chat"),
    ("updateChannelMessageViews", "message_views"),
    ("updateChannelMessageForwards", "message_views"),
    ("updateNewAuthorization", "new_login"),
    ("updatePeerBlocked", "user_blocked"),
];

const REASONS: [(&str, &str); 4] = [("Missed", "missed"), ("Disconnect", "disconnected"), ("Hangup", "hung_up"), ("Busy", "busy")];

#[derive(Clone)]
pub struct Phone {
    pub hash: i64,
    pub outgoing: bool,
    user: i64,
}

#[derive(Default)]
pub struct Memory {
    reactions: HashMap<(i64, i64), Vec<(i64, i64)>>,
    asked: HashMap<i64, Vec<i64>>,
    pub phones: HashMap<i64, Phone>,
    pub is_up: bool,
    albums: HashMap<(i64, String), (f64, Vec<Value>)>,
}

pub fn others(me: &Account, name: &str, update: &Value, state: Value) {
    for kind in KINDS.iter().filter(|k| k.0 == name).map(|k| k.1) {
        if me.inbox.borrow().wants(kind) {
            for body in shaped(me, kind, name, update, &state) {
                push(me, kind, &body);
            }
        }
    }
}

fn place(update: &Value) -> i64 {
    let whole = chat_id_of(&update["peer"]).or(update["channel_id"].as_i64().map(|id| -CHANNEL_BASE - id));
    whole.or(update["chat_id"].as_i64().map(|id| -id)).or(update["user_id"].as_i64()).unwrap_or(0)
}

fn now() -> i64 {
    util::wall() as i64
}

fn copy(out: &mut Value, name: &str, value: &Value) {
    if !value.is_null() {
        out[name] = value.clone();
    }
}

fn shaped(me: &Account, kind: &str, name: &str, update: &Value, state: &Value) -> Vec<Value> {
    let chat = || me.peers.borrow().chat(place(update));
    let mut out = match kind {
        "deleted_messages" => {
            let mut out = json!({ "message_ids": update["messages"] });
            if name == "updateDeleteChannelMessages" {
                out["chat"] = chat();
            }
            out
        }
        "message_reaction_count" => json!({ "chat": chat(), "message_id": update["msg_id"], "date": now(), "reactions": describe::reactions(&update["reactions"]) }),
        "message_reaction" => return reactions(me, update),
        "poll" => {
            let whole = me.inbox.borrow_mut().recent.poll(update);
            describe::poll(&whole, &me.peers.borrow())
        }
        "user_status" => {
            let mut out = json!({ "user": me.peers.borrow().user(place(update)) });
            describe::status(&mut out, &update["status"]);
            out
        }
        "chat_action" => action(me, update),
        "messages_read" => {
            let mut out = json!({ "chat": chat(), "message_id": if update["max_id"].is_null() { &update["read_max_id"] } else { &update["max_id"] }, "outgoing": name.ends_with("Outbox") });
            copy(&mut out, "message_thread_id", &update["top_msg_id"]);
            copy(&mut out, "unread_count", &update["still_unread_count"]);
            out
        }
        "chat_join_request" => return join_requests(me, update),
        "chat_updated" => {
            let mut out = json!({ "chat": chat(), "date": now() });
            copy(&mut out, "status", &standing(state));
            out
        }
        "story" => describe::story(&update["story"], place(update), &me.peers.borrow(), &mut me.inbox.borrow_mut().recent),
        "user_updated" => user(me, name, update),
        "pinned_messages" => json!({ "chat": chat(), "message_ids": update["messages"], "is_pinned": update["pinned"] == true }),
        "draft_message" => {
            let draft = &update["draft"];
            let mut out = json!({ "chat": chat(), "text": draft["message"].as_str().unwrap_or(""), "date": draft["date"].as_i64().unwrap_or_else(now) });
            copy(&mut out, "message_thread_id", &update["top_msg_id"]);
            if draft["entities"].is_array() {
                out["entities"] = from_telegram(&draft["entities"], &me.peers.borrow());
            }
            out
        }
        "call" => return call(me, &update["phone_call"]).into_iter().collect(),
        "video_chat" => video_chat(me, update),
        "message_views" => {
            let mut out = json!({ "chat": chat(), "message_id": update["id"] });
            copy(&mut out, "views", &update["views"]);
            copy(&mut out, "forwards", &update["forwards"]);
            out
        }
        "new_login" => {
            let mut out = json!({ "session_id": update["hash"].to_string(), "is_unconfirmed": update["unconfirmed"] == true });
            for name in ["date", "device", "location"] {
                copy(&mut out, name, &update[name]);
            }
            out
        }
        _ => {
            let id = chat_id_of(&update["peer_id"]).unwrap_or(0);
            let mut out = json!({ "is_blocked": update["blocked"] == true, "is_blocked_for_stories": update["blocked_my_stories_from"] == true });
            describe::who(&mut out, id, &me.peers.borrow(), ["user", "chat"]);
            out
        }
    };
    if out["chat"]["id"] == 0 {
        out.as_object_mut().map(|o| o.remove("chat"));
    }
    vec![out]
}

fn action(me: &Account, update: &Value) -> Value {
    let from = chat_id_of(&update["from_id"]).or(update["user_id"].as_i64()).unwrap_or(0);
    let peers = me.peers.borrow();
    let mut out = json!({ "chat": peers.chat(place(update)) });
    describe::who(&mut out, from, &peers, ["from", "sender_chat"]);
    out["action"] = edit::action_name(update["action"]["_"].as_str().unwrap_or("")).into();
    copy(&mut out, "progress", &update["action"]["progress"]);
    copy(&mut out, "message_thread_id", &update["top_msg_id"]);
    out
}

fn reactions(me: &Account, update: &Value) -> Vec<Value> {
    let (chat, now) = (place(update), now());
    let key = (chat, update["msg_id"].as_i64().unwrap_or(0));
    let recent = || update["reactions"]["recent_reactions"].as_array().into_iter().flatten();
    let stamp = |r: &Value| (chat_id_of(&r["peer_id"]).unwrap_or(0), r["date"].as_i64().unwrap_or(0));
    let mut inbox = me.inbox.borrow_mut();
    let known = &mut inbox.memory.reactions;
    if known.len() >= REMEMBERED {
        known.clear();
    }
    let before = known.insert(key, recent().map(stamp).collect()).unwrap_or_default();
    let newest = before.iter().map(|s| s.1).max().unwrap_or(0);
    let peers = me.peers.borrow();
    let mut out: Vec<(i64, Value)> = Vec::new();
    for one in recent().filter(|r| r["my"] != true && (r["unread"] == true || now - r["date"].as_i64().unwrap_or(0) < FRESH)) {
        let (who, date) = stamp(one);
        if before.contains(&(who, date)) || date < newest {
            continue;
        }
        let reaction = describe::reaction(&one["reaction"]);
        if let Some((_, body)) = out.iter_mut().find(|o| o.0 == who) {
            body["new_reaction"].as_array_mut().into_iter().for_each(|all| all.push(reaction.clone()));
            continue;
        }
        let mut body = json!({ "chat": peers.chat(chat), "message_id": update["msg_id"] });
        describe::who(&mut body, who, &peers, ["user", "actor_chat"]);
        body["date"] = date.into();
        body["old_reaction"] = json!([]);
        body["new_reaction"] = json!([reaction]);
        out.push((who, body));
    }
    out.into_iter().map(|o| o.1).collect()
}

fn join_requests(me: &Account, update: &Value) -> Vec<Value> {
    let chat = place(update);
    let now_there: Vec<i64> = update["recent_requesters"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
    let before = me.inbox.borrow_mut().memory.asked.insert(chat, now_there.clone()).unwrap_or_default();
    let peers = me.peers.borrow();
    let one = |id: &i64| json!({ "chat": peers.chat(chat), "from": peers.user(*id), "user_chat_id": id, "date": now(), "pending_count": update["requests_pending"] });
    now_there.iter().filter(|id| !before.contains(id)).map(one).collect()
}

fn standing(chat: &Value) -> Value {
    let has = |name: &str| chat[name] == true;
    match chat["_"].as_str() {
        None => return Value::Null,
        Some("channelForbidden" | "chatForbidden") => "kicked",
        _ if has("left") => "left",
        _ if has("deactivated") => "deactivated",
        _ if has("creator") => "creator",
        _ if chat["admin_rights"].is_object() => "administrator",
        _ if chat["banned_rights"].is_object() => "restricted",
        _ => "member",
    }
    .into()
}

fn user(me: &Account, name: &str, update: &Value) -> Value {
    let mut out = json!({ "user": me.peers.borrow().user(place(update)), "date": now() });
    let changed = match name {
        "updateUserName" => {
            for name in ["first_name", "last_name"] {
                copy(&mut out["user"], name, &update[name]);
            }
            let first = update["usernames"].as_array().and_then(|all| all.iter().find(|u| u["active"] == true));
            match (first, out["user"].as_object_mut()) {
                (Some(first), Some(user)) => user.insert("username".into(), first["username"].clone()),
                (None, Some(user)) => user.remove("username"),
                _ => None,
            };
            "name"
        }
        "updateUserPhone" => {
            copy(&mut out, "phone_number", &update["phone"]);
            "phone_number"
        }
        "updateUserEmojiStatus" => {
            let status = &update["emoji_status"];
            out["emoji_status_custom_emoji_id"] = status["document_id"].as_i64().map_or("".into(), |id| id.to_string().into());
            copy(&mut out, "emoji_status_expiration_date", &status["until"]);
            "emoji_status"
        }
        _ => "other",
    };
    out["changed"] = changed.into();
    out
}

fn call(me: &Account, call: &Value) -> Option<Value> {
    let id = call["id"].as_i64()?;
    let state = match call["_"].as_str()? {
        "phoneCallRequested" | "phoneCallWaiting" => "ringing",
        "phoneCallAccepted" => "accepted",
        "phoneCall" => "active",
        "phoneCallDiscarded" => "ended",
        _ => return None,
    };
    let mut inbox = me.inbox.borrow_mut();
    let phones = &mut inbox.memory.phones;
    if let (Some(caller), Some(called), Some(hash)) = (call["admin_id"].as_i64(), call["participant_id"].as_i64(), call["access_hash"].as_i64()) {
        let outgoing = caller == me.id;
        phones.insert(id, Phone { hash, user: if outgoing { called } else { caller }, outgoing });
    }
    let phone = if state == "ended" { phones.remove(&id) } else { phones.get(&id).cloned() };
    let mut out = json!({ "call_id": id.to_string(), "state": state, "is_video": call["video"] == true, "date": call["date"].as_i64().unwrap_or_else(now) });
    if let Some(phone) = phone {
        out["user"] = me.peers.borrow().user(phone.user);
        out["outgoing"] = phone.outgoing.into();
    }
    if state == "ended" {
        let reason = call["reason"]["_"].as_str().and_then(|name| REASONS.iter().find(|r| name.ends_with(r.0)));
        out["reason"] = reason.map_or("other", |r| r.1).into();
        out["duration"] = call["duration"].as_i64().unwrap_or(0).into();
    }
    Some(out)
}

fn video_chat(me: &Account, update: &Value) -> Value {
    let call = &update["call"];
    let mut out = json!({ "chat": me.peers.borrow().chat(place(update)), "video_chat_id": call["id"].to_string(), "is_active": call["_"] == "groupCall" });
    for (name, there) in [("title", "title"), ("member_count", "participants_count"), ("start_date", "schedule_date"), ("duration", "duration")] {
        copy(&mut out, name, &call[there]);
    }
    out
}

pub fn collect(me: &Account, body: &Value) {
    let Some(group) = body["media_group_id"].as_str().filter(|_| me.inbox.borrow().wants("album")) else { return };
    let key = (body["chat"]["id"].as_i64().unwrap_or(0), group.to_string());
    let mut inbox = me.inbox.borrow_mut();
    let entry = inbox.memory.albums.entry(key).or_default();
    entry.0 = if entry.1.len() + 1 >= MOST_IN_ALBUM { 0.0 } else { util::now() + ALBUM_WAIT };
    entry.1.push(body.clone());
    inbox.news.notify_one();
}

pub fn albums(me: &Account, now: f64) -> f64 {
    if me.inbox.borrow().memory.albums.is_empty() {
        return f64::INFINITY;
    }
    let ready: Vec<Vec<Value>> = {
        let all = &mut me.inbox.borrow_mut().memory.albums;
        let due: Vec<_> = all.iter().filter(|(_, album)| album.0 <= now).map(|(key, _)| key.clone()).collect();
        due.iter().filter_map(|key| all.remove(key)).map(|album| album.1).collect()
    };
    for mut messages in ready {
        messages.sort_by_key(|m| m["message_id"].as_i64());
        let ids: Vec<Value> = messages.iter().map(|m| m["message_id"].clone()).collect();
        let mut out = json!({});
        for name in ["message_id", "chat", "from", "sender_chat", "date", "outgoing", "media_group_id", "forward_origin", "reply_to_message", "message_thread_id"] {
            copy(&mut out, name, &messages[0][name]);
        }
        for name in ["caption", "caption_entities"] {
            if let Some(found) = messages.iter().find(|m| m["caption"].is_string()) {
                copy(&mut out, name, &found[name]);
            }
        }
        out["message_ids"] = ids.into();
        out["messages"] = messages.into();
        push(me, "album", &out);
    }
    me.inbox.borrow().memory.albums.values().map(|album| (album.0 - now).max(0.0)).fold(f64::INFINITY, f64::min)
}

pub fn connection(me: &Account) {
    let is_up = me.pool().first_up().is_some();
    if std::mem::replace(&mut me.inbox.borrow_mut().memory.is_up, is_up) != is_up && me.inbox.borrow().wants(CONNECTION) {
        push(me, CONNECTION, &json!({ "is_connected": is_up, "date": now() }));
    }
}
