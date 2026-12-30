// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::engine::put_bytes;
use crate::methods::account::profile;
use crate::methods::errors::{self, plainly};
use crate::methods::money::stars;
use crate::methods::params::{target, Params};
use crate::methods::{set, stories};
use crate::shapes::gift;
use serde_json::{json, Value};
use std::future::Future;
use std::rc::Rc;

const RIGHTS: [(&str, &str); 14] = [
    ("can_reply", "reply"),
    ("can_read_messages", "read_messages"),
    ("can_delete_sent_messages", "delete_sent_messages"),
    ("can_delete_all_messages", "delete_received_messages"),
    ("can_edit_name", "edit_name"),
    ("can_edit_bio", "edit_bio"),
    ("can_edit_profile_photo", "edit_profile_photo"),
    ("can_edit_username", "edit_username"),
    ("can_view_gifts_and_stars", "view_gifts"),
    ("can_convert_gifts_to_stars", "sell_gifts"),
    ("can_change_gift_settings", "change_gift_settings"),
    ("can_transfer_and_upgrade_gifts", "transfer_and_upgrade_gifts"),
    ("can_transfer_stars", "transfer_stars"),
    ("can_manage_stories", "manage_stories"),
];

const WITH_CONNECTION: u32 = 0xdd28_9f8e;
const DIRECT: [&str; 10] = ["messages.uploadMedia", "upload.", "contacts.", "users.get", "channels.get", "updates.", "auth.", "help.", "account.getBotBusinessConnection", "messages.getChats"];
const MOST_LINKS: usize = 10_000;

#[derive(Clone)]
pub struct Link {
    pub id: String,
    pub dc: i32,
    pub user: i64,
}

tokio::task_local! {
    static LINK: Link;
}

pub fn current(method: &str) -> Option<Link> {
    if DIRECT.iter().any(|start| method.starts_with(start)) {
        return None;
    }
    LINK.try_with(Clone::clone).ok()
}

pub fn wrapped(id: &str, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + id.len() + 12);
    out.extend_from_slice(&WITH_CONNECTION.to_le_bytes());
    put_bytes(&mut out, id.as_bytes());
    out.extend_from_slice(body);
    out
}

pub async fn keep<T>(link: Option<Link>, work: impl Future<Output = T>) -> T {
    match link {
        Some(link) => LINK.scope(link, work).await,
        None => work.await,
    }
}

pub fn here() -> Option<Link> {
    LINK.try_with(Clone::clone).ok()
}

pub fn rights(about: &Value) -> Value {
    let mut out = json!({});
    RIGHTS.iter().filter(|(_, there)| about[*there] == true).for_each(|(name, _)| out[*name] = true.into());
    out
}

pub fn learn(me: &Account, about: &Value) {
    let (Some(id), Some(dc), Some(user)) = (about["connection_id"].as_str(), about["dc_id"].as_i64(), about["user_id"].as_i64()) else { return };
    let mut known = me.links.borrow_mut();
    if known.len() >= MOST_LINKS {
        known.clear();
    }
    known.insert(id.into(), Link { id: id.into(), dc: dc as i32, user });
}

pub fn shown(me: &Account, about: &Value) -> Value {
    learn(me, about);
    let mut out = json!({ "id": about["connection_id"], "user": me.peers.borrow().user(about["user_id"].as_i64().unwrap_or(0)), "user_chat_id": about["user_id"], "date": about["date"], "is_enabled": about["disabled"] != true });
    if about["rights"].is_object() {
        out["rights"] = rights(&about["rights"]);
    }
    out
}

async fn about(me: &Rc<Account>, id: &str) -> Result<Value, ApiError> {
    let answer = me.call("account.getBotBusinessConnection", &json!({ "connection_id": id })).await.map_err(|e| match e.text.ends_with("CONNECTION_ID_INVALID") || e.text.ends_with("BUSINESS_CONNECTION_INVALID") {
        true => ApiError::bad("business connection not found").like(&e),
        false => plainly(e, ""),
    })?;
    let found = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateBotBusinessConnect");
    found.map(|u| u["connection"].clone()).ok_or_else(|| ApiError::bad("business connection not found"))
}

pub async fn get(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    Ok(shown(me, &about(me, &params.needed("business_connection_id")?).await?))
}

pub async fn within<T>(me: &Rc<Account>, id: &str, work: impl Future<Output = Result<T, ApiError>>) -> Result<T, ApiError> {
    if !me.is_bot {
        return Err(ApiError::bad("business_connection_id belongs to bots"));
    }
    let known = me.links.borrow().get(id).cloned();
    if known.is_none() {
        learn(me, &about(me, id).await?);
    }
    let link = known.or_else(|| me.links.borrow().get(id).cloned()).ok_or_else(|| ApiError::bad("business connection not found"))?;
    LINK.scope(link, work).await
}

pub async fn run(me: &Rc<Account>, method: &str, params: &Params) -> Result<Option<Value>, ApiError> {
    let user = here().map(|l| l.user).unwrap_or(me.id);
    let done = async {
        Ok(Some(match method {
            "getbusinessconnection" => get(me, params).await?,
            "readbusinessmessage" => {
                let ask = json!({ "peer": target(me, params, "chat_id").await?, "max_id": params.message_id()? });
                set(me, "messages.readHistory", ask).await?
            }
            "deletebusinessmessages" => set(me, "messages.deleteMessages", json!({ "revoke": true, "id": params.ids("message_ids")? })).await?,
            "setbusinessaccountname" => {
                let ask = json!({ "first_name": params.needed("first_name")?, "last_name": params.whole_text("last_name").unwrap_or_default() });
                me.call("account.updateProfile", &ask).await.map_err(|e| plainly(e, ""))?;
                true.into()
            }
            "setbusinessaccountbio" => {
                me.call("account.updateProfile", &json!({ "about": params.whole_text("bio").unwrap_or_default() })).await.map_err(|e| plainly(e, ""))?;
                true.into()
            }
            "setbusinessaccountusername" => {
                errors::unchanged(me.call("account.updateUsername", &json!({ "username": params.text("username").unwrap_or_default() })).await).map_err(errors::of_username)?;
                true.into()
            }
            "setbusinessaccountprofilephoto" => profile::set_photo(me, params).await?,
            "removebusinessaccountprofilephoto" => {
                set(me, "photos.updateProfilePhoto", json!({ "fallback": params.flag("is_public"), "id": { "_": "inputPhotoEmpty" } })).await?
            }
            "setbusinessaccountgiftsettings" => {
                let kinds = params.whole("accepted_gift_types")?.unwrap_or(Value::Null);
                let settings = json!({ "_": "globalPrivacySettings", "display_gifts_button": params.flag("show_gift_button"), "disallowed_gifts": gift::disallowed(&kinds) });
                me.call("account.setGlobalPrivacySettings", &json!({ "settings": settings })).await.map_err(|e| plainly(e, ""))?;
                true.into()
            }
            "getbusinessaccountstarbalance" => stars::balance(&me.call("payments.getStarsStatus", &json!({ "peer": "me" })).await.map_err(|e| plainly(e, ""))?),
            "poststory" => stories::post(me, params, user).await?,
            "repoststory" => stories::repost(me, params, user).await?,
            _ => return Ok(None),
        }))
    };
    done.await
}
