// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::info::full;
use crate::accounts::peers::{chat_id_of, Peers};
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{PAGE, VIDEO_CHAT_GONE};
use crate::methods::errors::{name_in, plainly, unchanged};
use crate::methods::feed::peer_of;
use crate::methods::params::{people, person, target, Params};
use crate::methods::table::{listed, picked, text_of};
use crate::methods::{agreed, set};
use crate::shapes;
use crate::updates::kinds::video_chat_message;
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

async fn running(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    running_in(me, target(me, params, "chat_id").await?).await
}

async fn running_in(me: &Rc<Account>, chat: i64) -> Result<Value, ApiError> {
    let call = full(me, chat).await?.0["call"].take();
    if call.is_object() { Ok(call) } else { Err(ApiError::bad("the chat has no video chat.")) }
}

async fn inside(me: &Rc<Account>, params: &Params, method: &str, ask: &mut Value) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let known = me.inbox.borrow().memory.rooms.of(chat);
    ask["call"] = match &known {
        Some(call) => call.clone(),
        None => running_in(me, chat).await?,
    };
    let mut answer = me.call(method, ask).await;
    if known.is_some() && answer.as_ref().is_err_and(|e| VIDEO_CHAT_GONE.contains(&name_in(e))) {
        me.inbox.borrow_mut().memory.rooms.closed(&ask["call"]);
        let now = running_in(me, chat).await?;
        if now["id"] != ask["call"]["id"] {
            ask["call"] = now;
            answer = me.call(method, ask).await;
        }
    }
    unchanged(answer).map_err(|e| plainly(e, ""))
}

pub async fn send(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let random_id = utils::random_id();
    let mut ask = json!({ "random_id": random_id, "message": text_of(me, params, "text", "parse_mode", "entities")? });
    if params.get("sender_chat_id").is_some() {
        ask["send_as"] = target(me, params, "sender_chat_id").await?.into();
    }
    let answer = inside(me, params, "phone.sendGroupCallMessage", &mut ask).await?;
    let all = || answer["updates"].as_array().into_iter().flatten();
    let id = all().find(|u| u["_"] == "updateMessageID" && u["random_id"] == random_id).map(|u| u["id"].clone());
    let found = all().filter(|u| u["_"] == "updateGroupCallMessage").find(|u| id.as_ref().is_none_or(|id| u["message"]["id"] == *id));
    if let Some(found) = found {
        return Ok(video_chat_message(me, &found["call"], &found["message"]));
    }
    let from = peer_of(ask["send_as"].as_i64().unwrap_or(me.id));
    let made = json!({ "id": id, "from_id": from, "date": utils::wall() as i64, "message": ask["message"] });
    Ok(video_chat_message(me, &ask["call"], &made))
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "messages": params.ids("message_ids")?, "report_spam": params.flag("report_spam") });
    inside(me, params, "phone.deleteGroupCallMessages", &mut ask).await.map(agreed)
}

pub async fn delete_all(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "participant": person(me, params, "user_id").await?, "report_spam": params.flag("report_spam") });
    inside(me, params, "phone.deleteGroupCallParticipantMessages", &mut ask).await.map(agreed)
}

pub async fn settings(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    for (name, there) in [("allow_messages", "messages_enabled"), ("mute_new_members", "join_muted")] {
        if params.get(name).is_some() {
            ask[there] = params.flag(name).into();
        }
    }
    if ask.as_object().is_some_and(|all| all.is_empty()) {
        return Err(ApiError::bad("no setting was given."));
    }
    inside(me, params, "phone.toggleGroupCallSettings", &mut ask).await.map(agreed)
}

pub async fn start(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": target(me, params, "chat_id").await?, "random_id": utils::random_id() as i32 });
    if let Some(title) = params.text("title") {
        ask["title"] = title.into();
    }
    if let Some(date) = params.int("schedule_date").filter(|n| *n > 0) {
        ask["schedule_date"] = date.into();
    }
    let answer = me.call("phone.createGroupCall", &ask).await.map_err(|e| plainly(e, ""))?;
    let made = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateGroupCall");
    Ok(json!({ "video_chat_id": made.and_then(|u| u["call"]["id"].as_i64()).map(|id| id.to_string()) }))
}

pub async fn end(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let call = running(me, params).await?;
    set(me, "phone.discardGroupCall", json!({ "call": call })).await
}

pub async fn title(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let call = running(me, params).await?;
    set(me, "phone.editGroupCallTitle", json!({ "call": call, "title": params.text("title").unwrap_or_default() })).await
}

pub async fn invite(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let call = running(me, params).await?;
    set(me, "phone.inviteToGroupCall", json!({ "call": call, "users": people(me, params).await? })).await
}

pub async fn members(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "call": running(me, params).await?, "ids": [], "sources": [], "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(PAGE) });
    let answer = me.call("phone.getGroupParticipants", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let mut out = json!({ "total_count": answer["count"], "members": listed(&answer["participants"], |about| member(about, &peers)) });
    if let Some(next) = answer["next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    Ok(out)
}

pub fn member(about: &Value, peers: &Peers) -> Value {
    let mut out = picked(about, &[("date", "date"), ("active_date", "active_date"), ("volume", "volume"), ("bio", "about"), ("paid_star_count", "paid_stars_total")]);
    shapes::who(&mut out, chat_id_of(&about["peer"]).unwrap_or(0), peers, ["user", "sender_chat"]);
    for (name, on) in [("is_muted", about["muted"] == true), ("is_hand_raised", about["raise_hand_rating"].is_i64()), ("has_video", about["video"].is_object()), ("has_screen", about["presentation"].is_object()), ("can_self_unmute", about["can_self_unmute"] == true), ("is_left", about["left"] == true), ("is_just_joined", about["just_joined"] == true), ("is_muted_by_me", about["muted_by_you"] == true), ("is_volume_set_by_admin", about["volume_by_admin"] == true), ("is_me", about["self"] == true), ("has_joined_video", about["video_joined"] == true)] {
        out[name] = on.into();
    }
    out
}

pub async fn decline(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.int("call_id").ok_or_else(|| ApiError::bad("call_id is empty"))?;
    let phone = me.inbox.borrow().memory.phones.get(&id).cloned();
    let phone = phone.ok_or_else(|| ApiError::bad("call not found; it has ended, or updates of the kind call are not requested."))?;
    let reason = if phone.outgoing { "phoneCallDiscardReasonHangup" } else { "phoneCallDiscardReasonBusy" };
    let ask = json!({ "peer": { "_": "inputPhoneCall", "id": id, "access_hash": phone.hash }, "duration": 0, "reason": { "_": reason }, "connection_id": 0 });
    set(me, "phone.discardCall", ask).await
}
