// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::find::user;
use super::send::plainly;
use super::{chats_in, describe, set, target, Params};
use crate::accounts::peers::{channel_id, chat_id_of, id_in, CHANNEL_BASE};
use crate::accounts::{Account, ApiError};
use crate::util;
use serde_json::{json, Map, Value};
use std::rc::Rc;

const MOST: i64 = 100;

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

const CATEGORIES: [(&str, &str, &str); 8] = [
    ("users", "correspondents", "Correspondents"),
    ("groups", "groups", "Groups"),
    ("channels", "channels", "Channels"),
    ("bots", "bots_pm", "BotsPM"),
    ("inline_bots", "bots_inline", "BotsInline"),
    ("web_apps", "bots_app", "BotsApp"),
    ("calls", "phone_calls", "PhoneCalls"),
    ("forwards", "forward_users", "ForwardUsers"),
];

fn one_of<'a, T>(table: &'a [T], name: impl Fn(&T) -> &'static str, given: Option<String>, what: &str) -> Result<&'a T, ApiError> {
    let found = given.and_then(|given| table.iter().find(|one| name(one) == given));
    found.ok_or_else(|| ApiError::bad(format!("{what} must be one of: {}", table.iter().map(name).collect::<Vec<_>>().join(", "))))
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

pub async fn sessions(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("account.getAuthorizations", &json!({})).await?;
    let one = |s: &Value| {
        let mut out = json!({ "session_id": s["hash"].to_string() });
        for (name, there) in [("is_current", "current"), ("is_official_app", "official_app"), ("is_unconfirmed", "unconfirmed")] {
            out[name] = (s[there] == true).into();
        }
        for (name, there) in [("device", "device_model"), ("platform", "platform"), ("system_version", "system_version"), ("app_name", "app_name"), ("app_version", "app_version"), ("ip", "ip"), ("country", "country"), ("date", "date_created"), ("last_active_date", "date_active")] {
            out[name] = s[there].clone();
        }
        out
    };
    Ok(answer["authorizations"].as_array().into_iter().flatten().map(one).collect())
}

fn session(params: &Params) -> Result<i64, ApiError> {
    params.int("session_id").filter(|id| *id != 0).ok_or_else(|| ApiError::bad("session_id must be one of getMySessions, but not the current session"))
}

pub async fn end_session(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "account.resetAuthorization", json!({ "hash": session(params)? })).await
}

pub async fn end_others(me: &Rc<Account>) -> Result<Value, ApiError> {
    set(me, "auth.resetAuthorizations", json!({})).await
}

pub async fn confirm_session(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    set(me, "account.changeAuthorizationSettings", json!({ "hash": session(params)?, "confirmed": true })).await
}

pub async fn emoji_status(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut status = match params.int("emoji_status_custom_emoji_id") {
        Some(id) => json!({ "_": "emojiStatus", "document_id": id }),
        None => json!({ "_": "emojiStatusEmpty" }),
    };
    if let Some(until) = params.int("emoji_status_expiration_date").filter(|n| *n > 0 && status["document_id"].is_i64()) {
        status["until"] = until.into();
    }
    set(me, "account.updateEmojiStatus", json!({ "emoji_status": status })).await
}

pub async fn birthday(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    if let (Some(day), Some(month)) = (params.int("day"), params.int("month")) {
        ask["birthday"] = json!({ "_": "birthday", "day": day, "month": month });
        if let Some(year) = params.int("year") {
            ask["birthday"]["year"] = year.into();
        }
    } else if ["day", "month", "year"].iter().any(|name| params.get(name).is_some()) {
        return Err(ApiError::bad("day and month are both needed"));
    }
    set(me, "account.updateBirthday", ask).await
}

pub async fn personal_channel(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let channel = if params.get("chat_id").is_some() { target(me, params, "chat_id").await?.into() } else { json!({ "_": "inputChannelEmpty" }) };
    set(me, "account.updatePersonalChannel", json!({ "channel": channel })).await
}

pub async fn blocked(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let offset = params.int("offset").unwrap_or(0).max(0);
    let answer = me.call("contacts.getBlocked", &json!({ "offset": offset, "limit": params.limit(MOST) })).await?;
    let peers = me.peers.borrow();
    let one = |found: &Value| {
        let mut out = json!({ "date": found["date"] });
        describe::who(&mut out, chat_id_of(&found["peer_id"]).unwrap_or(0), &peers, ["user", "chat"]);
        out
    };
    let all: Vec<Value> = answer["blocked"].as_array().into_iter().flatten().map(one).collect();
    Ok(json!({ "total_count": answer["count"].as_i64().unwrap_or(offset + all.len() as i64), "blocked": all }))
}

pub async fn import(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(Value::Array(given)) = params.whole("contacts")? else { return Err(ApiError::bad("contacts must be a list")) };
    let text = |one: &Value, name: &str| one[name].as_str().map_or_else(|| one[name].as_i64().map(|n| n.to_string()).unwrap_or_default(), str::to_string);
    let entry = |(i, one): (usize, &Value)| match (text(one, "phone_number"), text(one, "first_name")) {
        (phone, first) if !phone.is_empty() && !first.is_empty() => Ok(json!({ "_": "inputPhoneContact", "client_id": i, "phone": phone, "first_name": first, "last_name": text(one, "last_name") })),
        _ => Err(ApiError::bad("every contact needs phone_number and first_name")),
    };
    let entries = given.iter().enumerate().map(entry).collect::<Result<Vec<_>, _>>()?;
    let answer = me.call("contacts.importContacts", &json!({ "contacts": entries })).await?;
    let list = |name: &str| answer[name].as_array().map_or(&[][..], Vec::as_slice);
    let users: Vec<Value> = list("users").iter().map(|u| user(me, u)).collect();
    let known = |i: usize| list("imported").iter().any(|c| c["client_id"] == i);
    let later = |i: usize| list("retry_contacts").iter().any(|c| *c == i);
    let phones = |wanted: &dyn Fn(usize) -> bool| given.iter().enumerate().filter(|(i, _)| wanted(*i)).map(|(_, one)| text(one, "phone_number")).collect::<Vec<_>>();
    Ok(json!({ "users": users, "not_found": phones(&|i| !known(i) && !later(i)), "try_later": phones(&later) }))
}

pub async fn top_chats(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let wanted = one_of(&CATEGORIES, |c| c.0, Some(params.text("filter").unwrap_or_else(|| "users".into())), "filter")?;
    let mut ask = json!({ "offset": params.int("offset").unwrap_or(0).max(0), "limit": params.limit(MOST), "hash": 0 });
    ask[wanted.1] = true.into();
    let answer = me.call("contacts.getTopPeers", &ask).await?;
    let name = format!("topPeerCategory{}", wanted.2);
    let found = answer["categories"].as_array().into_iter().flatten().find(|c| c["category"]["_"] == name).unwrap_or(&Value::Null);
    let peers = me.peers.borrow();
    Ok(found["peers"].as_array().into_iter().flatten().filter_map(|p| chat_id_of(&p["peer"])).map(|id| peers.chat(id)).collect())
}

pub async fn stars(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("payments.getStarsStatus", &json!({ "peer": "me" })).await?;
    let mut out = json!({ "amount": answer["balance"]["amount"] });
    if let Some(small) = answer["balance"]["nanos"].as_i64().filter(|n| *n != 0) {
        out["nanostar_amount"] = small.into();
    }
    Ok(out)
}

pub async fn reactions(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("messages.getAvailableReactions", &json!({ "hash": 0 })).await?;
    let one = |r: &Value| json!({ "emoji": r["reaction"], "title": r["title"], "is_premium": r["premium"] == true });
    Ok(answer["reactions"].as_array().into_iter().flatten().filter(|r| r["inactive"] != true).map(one).collect())
}

pub async fn sticker_sets(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("messages.getAllStickers", &json!({ "hash": 0 })).await?;
    Ok(answer["sets"].as_array().into_iter().flatten().map(|set| Value::Object(set_about(set))).collect())
}

pub fn set_about(set: &Value) -> Map<String, Value> {
    let kind = if set["emojis"] == true { "custom_emoji" } else if set["masks"] == true { "mask" } else { "regular" };
    let mut out = Map::new();
    for (name, value) in [("name", set["short_name"].clone()), ("title", set["title"].clone()), ("sticker_type", kind.into()), ("sticker_count", set["count"].clone())] {
        out.insert(name.into(), value);
    }
    out
}

pub async fn sticker_set(me: &Rc<Account>, params: &Params, add: bool) -> Result<Value, ApiError> {
    let name = params.needed("name")?;
    let set_of = json!({ "_": "inputStickerSetShortName", "short_name": name.rsplit('/').next() });
    match add {
        true => set(me, "messages.installStickerSet", json!({ "stickerset": set_of, "archived": false })).await,
        false => set(me, "messages.uninstallStickerSet", json!({ "stickerset": set_of })).await,
    }
}

pub async fn search(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = me.call("contacts.search", &json!({ "q": params.needed("query")?, "limit": params.limit(MOST) })).await.map_err(|e| match e.text.ends_with("SEARCH_QUERY_EMPTY") || e.text.ends_with("QUERY_TOO_SHORT") {
        true => ApiError::bad("the query is too short"),
        false => e,
    })?;
    let peers = me.peers.borrow();
    let list = |name: &str| answer[name].as_array().into_iter().flatten().filter_map(chat_id_of).map(|id| peers.chat(id)).collect::<Vec<_>>();
    Ok(json!({ "my_chats": list("my_results"), "chats": list("results") }))
}

pub async fn similar(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = if params.get("chat_id").is_some() { json!({ "channel": target(me, params, "chat_id").await? }) } else { json!({}) };
    let answer = me.call("channels.getChannelRecommendations", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let one = |item: &Value| {
        let mut out = peers.chat(id_in(item)?);
        if item["participants_count"].is_i64() {
            out["member_count"] = item["participants_count"].clone();
        }
        Some(out)
    };
    let all: Vec<Value> = answer["chats"].as_array().into_iter().flatten().filter_map(one).collect();
    Ok(json!({ "total_count": answer["count"].as_i64().unwrap_or(all.len() as i64), "chats": all }))
}

pub async fn web_app(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let bot = target(me, params, "bot").await?;
    let chat = if params.get("chat_id").is_some() { target(me, params, "chat_id").await? } else { bot };
    let mut ask = json!({ "peer": chat, "platform": params.text("platform").unwrap_or_else(|| "android".into()) });
    if let Some(start) = params.text("start_parameter") {
        ask["start_param"] = start.into();
    }
    let method = match (params.text("url"), params.text("name")) {
        (Some(url), _) => {
            ask["bot"] = bot.into();
            ask["url"] = url.into();
            "messages.requestWebView"
        }
        (None, Some(name)) => {
            ask["app"] = json!({ "_": "inputBotAppShortName", "bot_id": bot, "short_name": name });
            "messages.requestAppWebView"
        }
        _ => {
            ask["bot"] = bot.into();
            "messages.requestMainWebView"
        }
    };
    let answer = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(json!({ "url": answer["url"], "date": util::wall() as i64 }))
}
