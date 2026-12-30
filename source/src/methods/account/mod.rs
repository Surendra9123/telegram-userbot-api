// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod contacts;
pub mod password;
pub mod privacy;
pub mod profile;
pub mod sessions;

use crate::accounts::{Account, ApiError};
use crate::methods::bots::{business, commands};
use crate::methods::params::Params;
use crate::methods::table::{self, done, files, listed, picked, Row};
use crate::text::from_telegram;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("setcontactnote", "contacts.updateContactNote", "user_id>id:user ?note:words={\"_\":\"textWithEntities\",\"text\":\"\",\"entities\":[]}", done),
    Row("suggestbirthday", "users.suggestBirthday", "user_id>id:user birthday:birthday", done),
    Row("getuserprofileaudios", "users.getSavedMusic", "?user_id>id:user=\"me\" ?offset:int=0 ?limit:int=100 hash==0", |me, a| json!({ "total_count": a["count"], "audios": files(me, &a["documents"], "audio") })),
    Row("removeprofileaudio", "account.saveMusic", "unsave==true audio>id:file", done),
    Row("setprofileaudioposition", "account.saveMusic", "audio>id:file ?after_audio>after_id:file", done),
    Row("deleteprofilephotos", "photos.deletePhotos", "photos>id:files", done),
    Row("getdefaultemojistatuses", "account.getDefaultEmojiStatuses", "hash==0", |_, a| listed(&a["statuses"], |s| picked(s, &[("custom_emoji_id", "document_id#"), ("expiration_date", "until")]))),
    Row("setmyusernamesorder", "account.reorderUsernames", "usernames>order:texts", done),
    Row("setmyusernameactive", "account.toggleUsername", "username:text ?is_active>active:flag=true", done),
    Row("setmymainprofiletab", "account.setMainProfileTab", "main_profile_tab>tab:tab", done),
    Row("confirmmyrecoveryemail", "account.confirmPasswordEmail", "code:text", done),
    Row("getaccountlifetime", "account.getAccountTTL", "", |_, a| json!({ "days": a["days"] })),
    Row("setaccountlifetime", "account.setAccountTTL", "days>ttl:days", done),
    Row("setsessionlifetime", "account.setAuthorizationTTL", "days>authorization_ttl_days:int", done),
    Row("getglobalprivacysettings", "account.getGlobalPrivacySettings", "", |_, a| privacy::whole(a)),
    Row("getappconfig", "help.getAppConfig", "hash==0", |_, a| plain_json(&a["config"])),
    Row("getbusinessconnections", "account.getConnectedBots", "", connected),
    Row("getbusinesschatlinks", "account.getBusinessChatLinks", "", |me, a| listed(&a["links"], |l| chat_link(me, l))),
    Row("createbusinesschatlink", "account.createBusinessChatLink", "text>link:link", chat_link),
    Row("editbusinesschatlink", "account.editBusinessChatLink", "business_chat_link>slug:slug text>link:link", chat_link),
    Row("deletebusinesschatlink", "account.deleteBusinessChatLink", "business_chat_link>slug:slug", done),
    Row("pausebusinessbot", "account.toggleConnectedBotPaused", "chat_id>peer:chat ?is_paused>paused:flag=true", done),
    Row("removebusinessbotfromchat", "account.disablePeerConnectedBot", "chat_id>peer:chat", done),
];

fn plain_json(value: &Value) -> Value {
    match value["_"].as_str() {
        Some("jsonObject") => value["value"].as_array().into_iter().flatten().filter_map(|v| Some((v["key"].as_str()?.to_string(), plain_json(&v["value"])))).collect::<serde_json::Map<_, _>>().into(),
        Some("jsonArray") => listed(&value["value"], plain_json),
        Some("jsonNull") | None => Value::Null,
        Some(_) => value["value"].clone(),
    }
}

fn connected(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |c: &Value| {
        let mut out = picked(c, &[("device", "device"), ("date", "date"), ("location", "location")]);
        out["bot"] = me.peers.borrow().user(c["bot_id"].as_i64().unwrap_or(0));
        out["rights"] = business::rights(&c["rights"]);
        out
    };
    listed(&answer["connected_bots"], one)
}

fn chat_link(me: &Rc<Account>, link: &Value) -> Value {
    let mut out = picked(link, &[("business_chat_link", "link"), ("text", "message"), ("title", "title"), ("view_count", "views")]);
    if link["entities"].as_array().is_some_and(|l| !l.is_empty()) {
        out["entities"] = from_telegram(&link["entities"], &me.peers.borrow());
    }
    out
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getcontacts" => contacts::contacts(me).await?,
        "addcontact" => contacts::add_contact(me, p).await?,
        "deletecontacts" => contacts::delete_contacts(me, p).await?,
        "blockuser" => contacts::block(me, p, true).await?,
        "unblockuser" => contacts::block(me, p, false).await?,
        "setonlinestatus" => profile::online(me, p).await?,
        "importcontacts" => contacts::import(me, p).await?,
        "getblockedusers" => contacts::blocked(me, p).await?,
        "getmysessions" => sessions::sessions(me).await?,
        "terminatesession" => sessions::end_session(me, p).await?,
        "terminateothersessions" => sessions::end_others(me).await?,
        "confirmsession" => sessions::confirm_session(me, p).await?,
        "getmypasswordstate" => password::state(me).await?,
        "setmypassword" => password::change(me, p).await?,
        "setmyaccentcolor" => profile::color(me, p, false).await?,
        "setmyprofileaccentcolor" => profile::color(me, p, true).await?,
        "setglobalprivacysettings" => privacy::set_whole(me, p).await?,
        "getprivacy" => privacy::privacy(me, p, false).await?,
        "setprivacy" => privacy::privacy(me, p, true).await?,
        "setmyemojistatus" => profile::emoji_status(me, p).await?,
        "setmybirthday" => profile::birthday(me, p).await?,
        "setmypersonalchannel" => profile::personal_channel(me, p).await?,
        "addprofileaudio" => profile::add_audio(me, p).await?,
        "getmyname" | "setmyname" | "getmydescription" | "setmydescription" | "getmyshortdescription" | "setmyshortdescription" if p.get("bot_user_id").is_some() => {
            let (set, name) = (method.starts_with('s'), if method.ends_with("name") { "name" } else if method.ends_with("shortdescription") { "short_description" } else { "description" });
            commands::about(me, p, name, set).await?
        }
        "getmyname" => profile::name(me).await?,
        "setmyname" => profile::set_name(me, p).await?,
        "setmydescription" | "setmyshortdescription" => profile::set_about(me, p).await?,
        "setmyusername" => profile::set_username(me, p).await?,
        "setmyprofilephoto" => profile::set_photo(me, p).await?,
        "removemyprofilephoto" => profile::remove_photo(me, p).await?,
        "getmydescription" => json!({ "description": profile::about(me).await? }),
        "getmyshortdescription" => json!({ "short_description": profile::about(me).await? }),
        _ => return table::run(me, ROWS, method, p).await,
    }))
}
