// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::params::Params;
use super::table::{self, done, listed, noted, picked, put_yes, Row};
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::telegram::CHANNEL_BASE;
use crate::files::id::Place;
use crate::shapes::file;
use crate::text::from_telegram;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getnewsfeed", "feed.getFeed", "?folder_id>filter_id:int=0 ?from_read_position>offset_to_max_read:flag ?position>offset_position:position ?offset>add_offset:int=0 ?limit:int=100 hash==0", feed),
    Row("getrecommendednewsfeed", "feed.getForYou", "?query:text ?refresh:flag ?limit:int=100", for_you),
    Row("readnewsfeed", "feed.readFeed", "?folder_id>filter_id:int=0 position>max_position:position", done),
    Row("getnewsfeedcategories", "feed.getInterestCategories", "hash==0", categories),
    Row("setnewsfeedcategories", "feed.setInterestCategories", "category_ids:ints", done),
    Row("setnewsfeedmessageinterest", "feed.likePost|feed.dislikePost", "is_interesting:pick chat_id>peer:chat message_id>msg_id:int", done),
    Row("getnewsfeedsponsoredmessages", "feed.getSponsoredMessages", "?for_recommendations>for_you:flag", ads),
    Row("getsponsoredmessages", "messages.getSponsoredMessages", "chat_id>peer:chat ?message_id>msg_id:int", ads),
    Row("viewsponsoredmessage", "messages.viewSponsoredMessage", "sponsored_message_id>random_id:text", noted),
    Row("clicksponsoredmessage", "messages.clickSponsoredMessage", "sponsored_message_id>random_id:text ?is_media_click>media:flag ?from_fullscreen>fullscreen:flag", noted),
    Row("reportsponsoredmessage", "messages.reportSponsoredMessage", "sponsored_message_id>random_id:text ?option_id>option:text=\"\"", reported),
];

pub fn peer_of(chat: i64) -> Value {
    match chat {
        id if id > 0 => json!({ "_": "peerUser", "user_id": id }),
        id if id < -CHANNEL_BASE => json!({ "_": "peerChannel", "channel_id": -CHANNEL_BASE - id }),
        id => json!({ "_": "peerChat", "chat_id": -id }),
    }
}

fn position(at: &Value) -> Value {
    if at.is_object() { json!({ "date": at["date"], "chat_id": chat_id_of(&at["peer"]), "message_id": at["id"] }) } else { Value::Null }
}

fn feed(me: &Rc<Account>, answer: &Value) -> Value {
    let mut out = json!({ "messages": listed(&answer["messages"], |m| me.message(m).unwrap_or_default()) });
    for (name, there) in [("first_position", "max_position"), ("next_position", "min_position"), ("read_position", "read_max_position")] {
        if answer[there].is_object() {
            out[name] = position(&answer[there]);
        }
    }
    out
}

fn for_you(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |item: &Value| match item["_"].as_str() {
        Some("feedItemMessage") => json!({ "type": "message", "message": me.message(&item["message"]) }),
        Some("feedItemMessageGroup") => json!({ "type": "album", "messages": listed(&item["messages"], |m| me.message(m).unwrap_or_default()) }),
        _ => json!({ "type": "categories" }),
    };
    let mut out = json!({ "items": listed(&answer["items"], one) });
    if let Some(id) = answer["recommendation_id"].as_i64() {
        out["recommendation_id"] = id.to_string().into();
    }
    out
}

fn categories(_: &Rc<Account>, answer: &Value) -> Value {
    let one = |c: &Value| picked(c, &[("id", "id"), ("title", "title"), ("emoji", "emoji"), ("custom_emoji_id", "emoji_document_id#")]);
    json!({ "categories": listed(&answer["categories"], one), "selected_category_ids": answer["selected"].as_array().cloned().unwrap_or_default() })
}

fn ads(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |ad: &Value| {
        let mut out = picked(ad, &[
            ("sponsored_message_id", "random_id"), ("url", "url"), ("title", "title"), ("text", "message"), ("button_text", "button_text"), ("sponsor_info", "sponsor_info"),
            ("additional_info", "additional_info"), ("min_display_duration", "min_display_duration"), ("max_display_duration", "max_display_duration"),
        ]);
        put_yes(&mut out, ad, &[("is_recommended", "recommended"), ("can_be_reported", "can_report")]);
        if ad["entities"].is_array() {
            out["entities"] = from_telegram(&ad["entities"], &me.peers.borrow());
        }
        let place = Place { account: me.id, ..Place::default() };
        if ad["photo"].is_object() {
            out["sponsor_photo"] = file::photo(&ad["photo"], place);
        }
        file::media(&ad["media"], place).into_iter().for_each(|(name, value)| out[name] = value);
        out
    };
    let mut out = picked(answer, &[("messages_between", "posts_between"), ("start_delay", "start_delay"), ("between_delay", "between_delay"), ("first_after_messages", "first_after_posts")]);
    out["messages"] = listed(&answer["messages"], one);
    out
}

fn reported(_: &Rc<Account>, answer: &Value) -> Value {
    match answer["_"].as_str() {
        Some("channels.sponsoredMessageReportResultChooseOption") => {
            json!({ "status": "option_required", "title": answer["title"], "options": listed(&answer["options"], |o| json!({ "id": o["option"], "text": o["text"] })) })
        }
        Some("channels.sponsoredMessageReportResultAdsHidden") => json!({ "status": "ads_hidden" }),
        _ => json!({ "status": "reported" }),
    }
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    table::run(me, ROWS, method, p).await
}
