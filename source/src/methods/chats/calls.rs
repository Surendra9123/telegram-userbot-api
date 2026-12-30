// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::info::full;
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::PAGE;
use crate::methods::errors::plainly;
use crate::methods::params::{people, target, Params};
use crate::methods::set;
use crate::methods::table::{listed, picked};
use crate::shapes;
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

async fn running(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let call = full(me, chat).await?.0["call"].take();
    if call.is_object() { Ok(call) } else { Err(ApiError::bad("the chat has no video chat.")) }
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
    let one = |about: &Value| {
        let mut out = picked(about, &[("date", "date"), ("active_date", "active_date"), ("volume", "volume"), ("bio", "about"), ("paid_star_count", "paid_stars_total")]);
        shapes::who(&mut out, chat_id_of(&about["peer"]).unwrap_or(0), &peers, ["user", "sender_chat"]);
        for (name, on) in [("is_muted", about["muted"] == true), ("is_hand_raised", about["raise_hand_rating"].is_i64()), ("has_video", about["video"].is_object()), ("has_screen", about["presentation"].is_object()), ("can_self_unmute", about["can_self_unmute"] == true), ("is_left", about["left"] == true), ("is_just_joined", about["just_joined"] == true), ("is_muted_by_me", about["muted_by_you"] == true), ("is_volume_set_by_admin", about["volume_by_admin"] == true), ("is_me", about["self"] == true), ("has_joined_video", about["video_joined"] == true)] {
            out[name] = on.into();
        }
        out
    };
    let mut out = json!({ "total_count": answer["count"], "members": listed(&answer["participants"], one) });
    if let Some(next) = answer["next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    Ok(out)
}

pub async fn decline(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.int("call_id").ok_or_else(|| ApiError::bad("call_id is empty"))?;
    let phone = me.inbox.borrow().memory.phones.get(&id).cloned();
    let phone = phone.ok_or_else(|| ApiError::bad("call not found; it has ended, or updates of the kind call are not requested."))?;
    let reason = if phone.outgoing { "phoneCallDiscardReasonHangup" } else { "phoneCallDiscardReasonBusy" };
    let ask = json!({ "peer": { "_": "inputPhoneCall", "id": id, "access_hash": phone.hash }, "duration": 0, "reason": { "_": reason }, "connection_id": 0 });
    set(me, "phone.discardCall", ask).await
}
