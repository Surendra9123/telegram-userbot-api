// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{channel_id, CHANNEL_BASE};
use crate::accounts::{Account, ApiError};
use crate::methods::errors::plainly;
use crate::methods::params::{chats_in, Params};
use crate::shapes::gift;
use serde_json::{json, Value};
use std::rc::Rc;

const SETTINGS: [(&str, &str); 14] = [
    ("last_seen", "StatusTimestamp"),
    ("profile_photo", "ProfilePhoto"),
    ("bio", "About"),
    ("birthday", "Birthday"),
    ("phone_number", "PhoneNumber"),
    ("find_by_phone_number", "AddedByPhone"),
    ("forwards", "Forwards"),
    ("invites", "ChatInvite"),
    ("calls", "PhoneCall"),
    ("peer_to_peer_calls", "PhoneP2P"),
    ("voice_messages", "VoiceMessages"),
    ("messages", "NoPaidMessages"),
    ("gifts", "StarGiftsAutoSave"),
    ("music", "SavedMusic"),
];

const AUDIENCES: [(&str, &str); 4] = [("everybody", "AllowAll"), ("contacts", "AllowContacts"), ("close_friends", "AllowCloseFriends"), ("nobody", "DisallowAll")];

pub fn one_of<'a, T>(table: &'a [T], name: impl Fn(&T) -> &'static str, given: Option<String>, what: &str) -> Result<&'a T, ApiError> {
    let found = given.and_then(|given| table.iter().find(|one| name(one) == given));
    found.ok_or_else(|| ApiError::bad(format!("{what} must be one of: {}", table.iter().map(name).collect::<Vec<_>>().join(", "))))
}

const NEW_CHATS: [(&str, &str, bool); 6] = [
    ("archive_and_mute_new_chats", "archive_and_mute_new_noncontact_peers", true),
    ("keep_unmuted_chats_archived", "keep_archived_unmuted", true),
    ("keep_chats_from_folders_archived", "keep_archived_folders", true),
    ("show_read_date", "hide_read_marks", false),
    ("allow_new_chats_from_unknown_users", "new_noncontact_peers_require_premium", false),
    ("show_gift_button", "display_gifts_button", true),
];

pub fn whole(about: &Value) -> Value {
    let mut out = json!({ "accepted_gift_types": gift::accepted(&about["disallowed_gifts"]) });
    NEW_CHATS.iter().for_each(|(name, there, same)| out[*name] = ((about[*there] == true) == *same).into());
    if about["noncontact_peers_paid_stars"].is_i64() {
        out["incoming_paid_message_star_count"] = about["noncontact_peers_paid_stars"].clone();
    }
    out
}

pub async fn set_whole(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut settings = me.call("account.getGlobalPrivacySettings", &json!({})).await.map_err(|e| plainly(e, ""))?;
    for (name, there, same) in NEW_CHATS.iter().filter(|n| params.get(n.0).is_some()) {
        settings[*there] = (params.flag(name) == *same).into();
    }
    if let Some(stars) = params.int("incoming_paid_message_star_count") {
        settings["noncontact_peers_paid_stars"] = stars.into();
    }
    if let Some(kinds) = params.whole("accepted_gift_types")? {
        settings["disallowed_gifts"] = gift::disallowed(&kinds);
    }
    me.call("account.setGlobalPrivacySettings", &json!({ "settings": settings })).await.map(|a| whole(&a)).map_err(|e| plainly(e, ""))
}

pub async fn rules(me: &Rc<Account>, params: &Params) -> Result<Vec<Value>, ApiError> {
    let audience = one_of(&AUDIENCES, |a| a.0, Some(params.text("privacy").unwrap_or_else(|| "everybody".into())), "privacy")?;
    let mut out = Vec::new();
    for (name, rule) in [("allowed_chat_ids", "Allow"), ("forbidden_chat_ids", "Disallow")] {
        let all = chats_in(me, params, name).await?;
        let users: Vec<i64> = all.iter().copied().filter(|id| *id > 0).collect();
        let chats: Vec<i64> = all.iter().filter(|id| **id < 0).map(|id| channel_id(*id).unwrap_or(-id)).collect();
        if !users.is_empty() {
            out.push(json!({ "_": format!("inputPrivacyValue{rule}Users"), "users": users }));
        }
        if !chats.is_empty() {
            out.push(json!({ "_": format!("inputPrivacyValue{rule}ChatParticipants"), "chats": chats }));
        }
    }
    for (name, rule) in [("allow_premium_users", "AllowPremium"), ("allow_bots", "AllowBots")] {
        if params.flag(name) {
            out.push(json!({ "_": format!("inputPrivacyValue{rule}") }));
        }
    }
    out.push(json!({ "_": format!("inputPrivacyValue{}", audience.1) }));
    Ok(out)
}

fn audience(me: &Account, setting: &str, answer: &Value) -> Value {
    let peers = me.peers.borrow();
    let mut out = json!({ "setting": setting, "privacy": "nobody", "allowed_chats": [], "forbidden_chats": [], "allow_premium_users": false, "allow_bots": false });
    let whole = |id: i64| {
        let channel = -CHANNEL_BASE - id;
        if peers.knows(channel) { channel } else { -id }
    };
    for rule in answer["rules"].as_array().into_iter().flatten() {
        let name = rule["_"].as_str().unwrap_or("").trim_start_matches("privacyValue");
        let list = if name.starts_with("Allow") { "allowed_chats" } else { "forbidden_chats" };
        let ids = |field: &str| rule[field].as_array().into_iter().flatten().filter_map(Value::as_i64).collect::<Vec<_>>();
        let more: Vec<Value> = ids("users").into_iter().chain(ids("chats").into_iter().map(whole)).map(|id| peers.chat(id)).collect();
        out[list].as_array_mut().into_iter().for_each(|all| all.extend(more.iter().cloned()));
        match name {
            "AllowPremium" => out["allow_premium_users"] = true.into(),
            "AllowBots" => out["allow_bots"] = true.into(),
            name => if let Some(found) = AUDIENCES[..3].iter().find(|a| a.1 == name) {
                out["privacy"] = found.0.into();
            }
        }
    }
    out
}

pub async fn privacy(me: &Rc<Account>, params: &Params, change: bool) -> Result<Value, ApiError> {
    let setting = one_of(&SETTINGS, |s| s.0, params.text("setting"), "setting")?;
    let key = json!({ "_": format!("inputPrivacyKey{}", setting.1) });
    let answer = match change {
        true if params.get("privacy").is_none() => return Err(ApiError::bad("privacy is empty")),
        true => me.call("account.setPrivacy", &json!({ "key": key, "rules": rules(me, params).await? })).await,
        false => me.call("account.getPrivacy", &json!({ "key": key })).await,
    };
    Ok(audience(me, setting.0, &answer.map_err(|e| plainly(e, ""))?))
}
