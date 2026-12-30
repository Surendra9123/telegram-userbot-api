// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::info;
use crate::accounts::peers::{channel_id, chat_id_of, Peers};
use crate::accounts::{Account, ApiError};
use crate::methods::errors::{plainly, unchanged};
use crate::methods::params::{people, person, target, Params};
use crate::methods::{agreed, repeat};
use crate::schema::encode::truth;
use serde_json::{json, Map, Value};
use std::rc::Rc;

const RIGHTS: [(&str, &str); 18] = [
    ("is_anonymous", "anonymous"),
    ("can_manage_chat", "other"),
    ("can_delete_messages", "delete_messages"),
    ("can_manage_video_chats", "manage_call"),
    ("can_restrict_members", "ban_users"),
    ("can_promote_members", "add_admins"),
    ("can_change_info", "change_info"),
    ("can_invite_users", "invite_users"),
    ("can_post_stories", "post_stories"),
    ("can_edit_stories", "edit_stories"),
    ("can_delete_stories", "delete_stories"),
    ("can_post_messages", "post_messages"),
    ("can_edit_messages", "edit_messages"),
    ("can_pin_messages", "pin_messages"),
    ("can_manage_topics", "manage_topics"),
    ("can_manage_direct_messages", "manage_direct_messages"),
    ("can_manage_tags", "manage_ranks"),
    ("can_send_welcome_messages", "manage_welcome_messages"),
];

const IN_CHANNELS: [&str; 3] = ["can_post_messages", "can_edit_messages", "can_manage_direct_messages"];
const IN_GROUPS: [&str; 3] = ["can_pin_messages", "can_manage_topics", "can_manage_tags"];
const OF_A_GROUP: [&str; 7] = ["can_manage_chat", "can_delete_messages", "can_manage_video_chats", "can_restrict_members", "can_change_info", "can_invite_users", "can_pin_messages"];
const MEDIA: [&str; 6] = ["can_send_audios", "can_send_documents", "can_send_photos", "can_send_videos", "can_send_video_notes", "can_send_voice_notes"];
const PERMISSIONS: [(&str, &[&str]); 16] = [
    ("can_send_messages", &["send_plain"]),
    ("can_send_audios", &["send_audios"]),
    ("can_send_documents", &["send_docs"]),
    ("can_send_photos", &["send_photos"]),
    ("can_send_videos", &["send_videos"]),
    ("can_send_video_notes", &["send_roundvideos"]),
    ("can_send_voice_notes", &["send_voices"]),
    ("can_send_polls", &["send_polls"]),
    ("can_send_other_messages", &["send_stickers", "send_gifs", "send_games", "send_inline"]),
    ("can_add_web_page_previews", &["embed_links"]),
    ("can_react_to_messages", &["send_reactions"]),
    ("can_edit_tag", &["edit_rank"]),
    ("can_change_info", &["change_info"]),
    ("can_invite_users", &["invite_users"]),
    ("can_pin_messages", &["pin_messages"]),
    ("can_manage_topics", &["manage_topics"]),
];

const FOREVER: i64 = 0x7fff_ffff;
const MOST: i64 = 200;
const ONLY_CHANNELS: &str = "method is available only in supergroup and channel chats";
const ONLY_SUPERGROUPS: &str = "method is available only in supergroups";

pub async fn leave(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.leaveChannel", &json!({ "channel": chat })).await,
        None if chat < 0 => me.call("messages.deleteChatUser", &json!({ "chat_id": -chat, "user_id": "me" })).await,
        None => return Err(ApiError::bad("a private chat cannot be left")),
    };
    match answer {
        Err(e) if !e.text.ends_with("USER_NOT_PARTICIPANT") => Err(plainly(e, "")),
        _ => Ok(true.into()),
    }
}

pub async fn online_count(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = me.call("messages.getOnlines", &json!({ "peer": target(me, params, "chat_id").await? })).await.map_err(|e| plainly(e, ""))?;
    Ok(answer["onlines"].clone())
}

pub async fn forget_member(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = json!({ "channel": target(me, params, "chat_id").await?, "participant": person(me, params, "user_id").await? });
    repeat(me, "channels.deleteParticipantHistory", ask).await
}

fn all_with_off(banned: &Value) -> impl Iterator<Item = (&'static str, bool)> + '_ {
    let is = |name: &str| banned[name] == true;
    let (nothing, no_words, no_media) = (is("view_messages"), is("send_messages"), is("send_media"));
    PERMISSIONS.iter().map(move |(name, there)| {
        let sending = || name.starts_with("can_send") || *name == "can_add_web_page_previews";
        (*name, nothing || no_words && sending() || no_media && MEDIA.contains(name) || there.iter().any(|n| is(n)))
    })
}

pub fn permissions(banned: &Value) -> Map<String, Value> {
    all_with_off(banned).map(|(name, is_off)| (name.into(), (!is_off).into())).collect()
}

pub fn denied(banned: &Value) -> Value {
    all_with_off(banned).filter(|(_, is_off)| *is_off).map(|(name, _)| Value::from(name)).collect()
}

pub fn rights_given(params: &Params) -> Value {
    let mut out = json!({ "_": "chatAdminRights" });
    RIGHTS.iter().filter(|(name, _)| params.flag(name)).for_each(|(_, there)| out[*there] = true.into());
    out
}

pub fn rights_shown(rights: &Value, channel: bool) -> Value {
    let not_there = if channel { &IN_GROUPS } else { &IN_CHANNELS };
    RIGHTS.iter().filter(|(name, _)| !not_there.contains(name)).map(|(name, there)| (name.to_string(), Value::from(rights[*there] == true))).collect::<Map<_, _>>().into()
}

fn banned_rights(params: &Params, until: i64) -> Result<Value, ApiError> {
    let given = params.whole("permissions")?.filter(Value::is_object).ok_or_else(|| ApiError::bad("permissions must be an object"))?;
    let has = |name: &str| given.get(name).is_some_and(|v| !v.is_null());
    let yes = |name: &str| truth(&given[name]).unwrap_or(false);
    let alone = params.flag("use_independent_chat_permissions");
    let all_media = !MEDIA.iter().any(|n| has(n)) && yes("can_send_media_messages");
    let wide = !alone && (yes("can_send_other_messages") || yes("can_add_web_page_previews"));
    let messages = yes("can_send_messages") || !alone && (wide || all_media || yes("can_send_polls"));
    let mut out = json!({ "_": "chatBannedRights", "until_date": until });
    for (name, there) in PERMISSIONS {
        let on = match name {
            "can_send_messages" => messages,
            "can_react_to_messages" if !has(name) => yes("can_send_messages") || !alone && all_media,
            "can_edit_tag" | "can_manage_topics" if !has(name) => yes("can_pin_messages"),
            name if MEDIA.contains(&name) => yes(name) || all_media || wide,
            name => yes(name),
        };
        there.iter().for_each(|n| out[*n] = (!on).into());
    }
    Ok(out)
}

fn until(value: &Value) -> i64 {
    value.as_i64().filter(|n| *n < FOREVER).unwrap_or(0)
}

pub fn member(about: &Value, peers: &Peers, chat: i64) -> Option<Value> {
    let kind = about["_"].as_str()?;
    let id = about["user_id"].as_i64().or_else(|| chat_id_of(&about["peer"]))?;
    let mut out = Map::new();
    let mut put = |name: &str, value: Value| {
        if !value.is_null() && value != "" {
            out.insert(name.into(), value);
        }
    };
    if id > 0 { put("user", peers.user(id)) } else { put("chat", peers.chat(id)) }
    put("joined_date", about["date"].clone());
    for (name, there) in [("invited_by", "inviter_id"), ("promoted_by", "promoted_by"), ("restricted_by", "kicked_by")] {
        if let Some(who) = about[there].as_i64() {
            put(name, peers.user(who));
        }
    }
    let rights = &about["admin_rights"];
    match kind {
        "channelParticipantCreator" | "chatParticipantCreator" => {
            put("status", "creator".into());
            put("is_anonymous", (rights["anonymous"] == true).into());
            put("custom_title", about["rank"].clone());
        }
        "channelParticipantAdmin" => {
            put("status", "administrator".into());
            put("can_be_edited", (about["can_edit"] == true).into());
            let channel = peers.chat(chat)["type"] == "channel";
            for (name, there) in RIGHTS {
                if !(if channel { &IN_GROUPS } else { &IN_CHANNELS }).contains(&name) {
                    put(name, (rights[there] == true).into());
                }
            }
            put("custom_title", about["rank"].clone());
        }
        "chatParticipantAdmin" => {
            put("status", "administrator".into());
            put("can_be_edited", false.into());
            for (name, _) in RIGHTS {
                if !IN_CHANNELS.contains(&name) {
                    put(name, OF_A_GROUP.contains(&name).into());
                }
            }
            put("custom_title", about["rank"].clone());
        }
        "channelParticipantBanned" => {
            let banned = &about["banned_rights"];
            if banned["view_messages"] == true {
                put("status", "kicked".into());
            } else {
                put("status", "restricted".into());
                put("is_member", (about["left"] != true).into());
                permissions(banned).into_iter().for_each(|(name, value)| put(&name, value));
                put("tag", about["rank"].clone());
            }
            put("until_date", until(&banned["until_date"]).into());
        }
        "channelParticipantLeft" => put("status", "left".into()),
        _ => {
            put("status", "member".into());
            put("tag", about["rank"].clone());
            put("until_date", about["subscription_until_date"].clone());
        }
    }
    Some(Value::Object(out))
}

async fn in_group(me: &Rc<Account>, chat: i64) -> Result<Vec<Value>, ApiError> {
    let (mut full, _) = info::full(me, chat).await?;
    match full["participants"]["participants"].take() {
        Value::Array(all) => Ok(all),
        _ => Err(ApiError::new(403, "Forbidden: this account is not a member of the chat")),
    }
}

async fn about(me: &Rc<Account>, chat: i64, who: i64) -> Result<Value, ApiError> {
    let gone = json!({ "_": "channelParticipantLeft", "peer": { "_": "peerUser", "user_id": who } });
    if channel_id(chat).is_some() {
        return match me.call("channels.getParticipant", &json!({ "channel": chat, "participant": who })).await {
            Ok(mut answer) => Ok(answer["participant"].take()),
            Err(e) if e.text.ends_with("USER_NOT_PARTICIPANT") => Ok(gone),
            Err(e) => Err(plainly(e, "")),
        };
    }
    if chat < 0 {
        return Ok(in_group(me, chat).await?.into_iter().find(|p| p["user_id"] == who).unwrap_or(gone));
    }
    match who == chat || who == me.id {
        true => Ok(json!({ "_": "chatParticipant", "user_id": who })),
        false => Err(ApiError::bad("user not found")),
    }
}

fn shown(me: &Account, about: &Value, chat: i64) -> Result<Value, ApiError> {
    member(about, &me.peers.borrow(), chat).ok_or_else(|| ApiError::bad("user not found"))
}

pub async fn one(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, "user_id").await?;
    shown(me, &about(me, chat, who).await?, chat)
}

pub async fn list(me: &Rc<Account>, params: &Params, only: Option<&str>) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let wanted = only.map(str::to_string).or(params.text("filter")).unwrap_or_else(|| "recent".into());
    let query = params.text("query").unwrap_or_default();
    let offset = params.int("offset").unwrap_or(0).max(0);
    let limit = params.limit(MOST);
    if chat > 0 {
        return Err(ApiError::bad("there are no members in a private chat"));
    }
    let (total, found) = if channel_id(chat).is_some() {
        let filter = match wanted.as_str() {
            "recent" if query.is_empty() => json!({ "_": "channelParticipantsRecent" }),
            "recent" | "search" => json!({ "_": "channelParticipantsSearch", "q": query }),
            "administrators" => json!({ "_": "channelParticipantsAdmins" }),
            "bots" => json!({ "_": "channelParticipantsBots" }),
            "contacts" => json!({ "_": "channelParticipantsContacts", "q": query }),
            "restricted" => json!({ "_": "channelParticipantsBanned", "q": query }),
            "banned" => json!({ "_": "channelParticipantsKicked", "q": query }),
            _ => return Err(ApiError::bad("filter must be recent, search, administrators, bots, contacts, restricted or banned")),
        };
        let ask = json!({ "channel": chat, "filter": filter, "offset": offset, "limit": limit });
        let mut answer = me.call("channels.getParticipants", &ask).await.map_err(|e| plainly(e, ""))?;
        let Value::Array(all) = answer["participants"].take() else { return Err(ApiError::bad("the member list is not available")) };
        (answer["count"].as_i64().unwrap_or(0), all)
    } else {
        let all = in_group(me, chat).await?;
        let users: Vec<Value> = all.iter().map(|p| me.peers.borrow().user(p["user_id"].as_i64().unwrap_or(0))).collect();
        let fits = |(about, user): &(Value, Value)| match wanted.as_str() {
            "administrators" => about["_"] != "chatParticipant",
            "bots" => user["is_bot"] == true,
            _ => ["first_name", "last_name", "username"].iter().any(|n| user[*n].as_str().is_some_and(|t| t.to_lowercase().contains(&query.to_lowercase()))),
        };
        let all: Vec<Value> = all.into_iter().zip(users).filter(fits).map(|p| p.0).collect();
        (all.len() as i64, all.into_iter().skip(offset as usize).take(limit as usize).collect())
    };
    let members = found.iter().map(|p| shown(me, p, chat)).collect::<Result<Vec<_>, _>>()?;
    Ok(json!({ "total_count": total, "members": members }))
}

pub async fn administrators(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    if target(me, params, "chat_id").await? > 0 {
        return Err(ApiError::bad("there are no administrators in the private chat"));
    }
    let bots = params.flag("return_bots");
    let mut found = list(me, params, Some("administrators")).await?;
    let Value::Array(all) = found["members"].take() else { return Ok(json!([])) };
    Ok(all.into_iter().filter(|m| bots || m["user"]["is_bot"] != true).collect())
}

pub async fn count(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    if chat > 0 {
        return Ok((1 + (chat != me.id) as i64).into());
    }
    let (full, whole) = info::full(me, chat).await?;
    Ok(full["participants_count"].as_i64().or(whole["participants_count"].as_i64()).unwrap_or(0).into())
}

async fn restrict_to(me: &Rc<Account>, chat: i64, who: i64, rights: Value) -> Result<(), ApiError> {
    let ask = json!({ "channel": chat, "participant": who, "banned_rights": rights });
    unchanged(me.call("channels.editBanned", &ask).await).map(|_| ()).map_err(|e| plainly(e, ""))
}

fn out_until(date: i64) -> Value {
    json!({ "_": "chatBannedRights", "view_messages": true, "until_date": date })
}

pub async fn ban(me: &Rc<Account>, params: &Params, field: &str) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, field).await?;
    if chat > 0 {
        return Err(ApiError::bad("can't ban members in private chats"));
    }
    let clear = params.flag("revoke_messages");
    if channel_id(chat).is_none() {
        me.call("messages.deleteChatUser", &json!({ "chat_id": -chat, "user_id": who, "revoke_history": clear })).await.map_err(|e| plainly(e, ""))?;
        return Ok(true.into());
    }
    restrict_to(me, chat, who, out_until(params.int("until_date").unwrap_or(0))).await?;
    while clear {
        let answer = me.call("channels.deleteParticipantHistory", &json!({ "channel": chat, "participant": who })).await.map_err(|e| plainly(e, "delete"))?;
        if answer["offset"].as_i64().unwrap_or(0) <= 0 {
            break;
        }
    }
    Ok(true.into())
}

pub async fn unban(me: &Rc<Account>, params: &Params, field: &str) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, field).await?;
    if channel_id(chat).is_none() {
        return Err(ApiError::bad(ONLY_CHANNELS));
    }
    let now = if who > 0 { about(me, chat, who).await? } else { Value::Null };
    let banned = who < 0 || now["_"] == "channelParticipantBanned" && now["banned_rights"]["view_messages"] == true;
    let inside = !banned && now["_"] != "channelParticipantLeft" && now["left"] != true;
    if inside && !params.flag("only_if_banned") {
        restrict_to(me, chat, who, out_until(0)).await?;
    } else if !banned {
        return Ok(true.into());
    }
    restrict_to(me, chat, who, json!({ "_": "chatBannedRights", "until_date": 0 })).await?;
    Ok(true.into())
}

fn is_supergroup(me: &Account, chat: i64) -> bool {
    channel_id(chat).is_some() && me.peers.borrow().chat(chat)["type"] == "supergroup"
}

pub async fn restrict(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, "user_id").await?;
    let rights = banned_rights(params, params.int("until_date").unwrap_or(0))?;
    if !is_supergroup(me, chat) {
        return Err(ApiError::bad(ONLY_SUPERGROUPS));
    }
    restrict_to(me, chat, who, rights).await?;
    Ok(true.into())
}

pub async fn promote(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, "user_id").await?;
    let mut rights = json!({ "_": "chatAdminRights" });
    for (name, there) in RIGHTS {
        rights[there] = params.flag(name).into();
    }
    if params.flag("can_manage_voice_chats") {
        rights["manage_call"] = true.into();
    }
    let any = RIGHTS.iter().any(|r| rights[r.1] == true);
    let answer = if channel_id(chat).is_some() {
        if any {
            rights["other"] = true.into();
        }
        let mut ask = json!({ "channel": chat, "user_id": who, "admin_rights": rights });
        if let Some(title) = params.whole_text("custom_title") {
            ask["rank"] = title.into();
        }
        me.call("channels.editAdmin", &ask).await
    } else if chat < 0 {
        me.call("messages.editChatAdmin", &json!({ "chat_id": -chat, "user_id": who, "is_admin": any })).await
    } else {
        return Err(ApiError::bad("can't promote members in private chats"));
    };
    unchanged(answer).map_err(|e| plainly(e, "")).map(agreed)
}

pub async fn title(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, "user_id").await?;
    if !is_supergroup(me, chat) {
        return Err(ApiError::bad(ONLY_SUPERGROUPS));
    }
    let now = about(me, chat, who).await?;
    if !now["admin_rights"].is_object() {
        return Err(ApiError::bad("user is not an administrator"));
    }
    let mut rights = now["admin_rights"].clone();
    rights["_"] = "chatAdminRights".into();
    let ask = json!({ "channel": chat, "user_id": who, "admin_rights": rights, "rank": params.whole_text("custom_title").unwrap_or_default() });
    unchanged(me.call("channels.editAdmin", &ask).await).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn tag(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = person(me, params, "user_id").await?;
    let ask = json!({ "peer": chat, "participant": who, "rank": params.whole_text("tag").unwrap_or_default() });
    unchanged(me.call("messages.editChatParticipantRank", &ask).await).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn defaults(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let rights = banned_rights(params, 0)?;
    unchanged(me.call("messages.editChatDefaultBannedRights", &json!({ "peer": chat, "banned_rights": rights })).await).map_err(|e| plainly(e, ""))?;
    Ok(true.into())
}

pub async fn invite(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let who = people(me, params).await?;
    let missing = |answer: &Value| -> Vec<Value> { answer["missing_invitees"].as_array().into_iter().flatten().map(|m| m["user_id"].clone()).collect() };
    let mut left = Vec::new();
    if channel_id(chat).is_some() {
        left = missing(&me.call("channels.inviteToChannel", &json!({ "channel": chat, "users": who })).await.map_err(|e| plainly(e, ""))?);
    } else {
        for user in who {
            let ask = json!({ "chat_id": -chat, "user_id": user, "fwd_limit": 100 });
            left.extend(missing(&me.call("messages.addChatUser", &ask).await.map_err(|e| plainly(e, ""))?));
        }
    }
    Ok(json!({ "missing_user_ids": left }))
}
