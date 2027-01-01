// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::recent::Recent;
use super::reply::add_reply;
use super::service::add_action;
use super::{blocks, button, file, gift, poll, query, service, Out};
use crate::accounts::peers::{chat_id_of, Peers};
use crate::files::id::Place;
use crate::shapes;
use crate::text::from_telegram;
use serde_json::{json, Map, Value};

pub fn origin(from: &Value, peers: &Peers) -> Value {
    let mut out = Out(Map::new());
    let source = chat_id_of(&from["from_id"]);
    match source {
        Some(id) if id > 0 => {
            out.put("type", "user");
            out.put("sender_user", peers.user(id));
        }
        Some(id) if from["channel_post"].is_i64() => {
            out.put("type", "channel");
            out.put("chat", peers.chat(id));
            out.copy("message_id", from, "channel_post");
            out.copy("author_signature", from, "post_author");
        }
        Some(id) => {
            out.put("type", "chat");
            out.put("sender_chat", peers.chat(id));
            out.copy("author_signature", from, "post_author");
        }
        None => {
            out.put("type", "hidden_user");
            out.copy("sender_user_name", from, "from_name");
        }
    }
    out.copy("date", from, "date");
    Value::Object(out.0)
}

fn location(geo: &Value) -> Value {
    let mut out = json!({ "latitude": geo["lat"], "longitude": geo["long"] });
    if let Some(radius) = geo.get("accuracy_radius") {
        out["horizontal_accuracy"] = radius.clone();
    }
    out
}

pub fn add_media(out: &mut Out, media: &Value, place: Place, peers: &Peers, recent: &mut Recent) -> bool {
    let kind = match media["_"].as_str().unwrap_or("messageMediaEmpty") {
        "messageMediaEmpty" | "messageMediaWebPage" => return false,
        "messageMediaPhoto" | "messageMediaDocument" => {
            file::references(media).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
            file::media(media, place).into_iter().for_each(|(name, value)| out.put(name, value));
            return true;
        }
        "messageMediaGeo" => {
            out.put("location", location(&media["geo"]));
            "location"
        }
        "messageMediaGeoLive" => {
            let mut place = location(&media["geo"]);
            for (name, there) in [("live_period", "period"), ("heading", "heading"), ("proximity_alert_radius", "proximity_notification_radius")] {
                if media[there].is_i64() {
                    place[name] = media[there].clone();
                }
            }
            out.put("location", place);
            "location"
        }
        "messageMediaVenue" => {
            let mut place = json!({ "location": location(&media["geo"]), "title": media["title"], "address": media["address"] });
            let names = if media["provider"] == "gplaces" { ["google_place_id", "google_place_type"] } else { ["foursquare_id", "foursquare_type"] };
            for (name, there) in names.into_iter().zip(["venue_id", "venue_type"]) {
                if media[there].as_str().is_some_and(|text| !text.is_empty()) {
                    place[name] = media[there].clone();
                }
            }
            out.put("venue", place);
            "venue"
        }
        "messageMediaContact" => {
            let mut contact = Out(Map::new());
            contact.copy("phone_number", media, "phone_number");
            contact.put("first_name", media["first_name"].clone());
            contact.copy("last_name", media, "last_name");
            contact.copy("vcard", media, "vcard");
            if media["user_id"].as_i64().is_some_and(|id| id != 0) {
                contact.copy("user_id", media, "user_id");
            }
            out.put("contact", contact.0);
            "contact"
        }
        "messageMediaDice" => {
            out.put("dice", json!({ "emoji": media["emoticon"], "value": media["value"] }));
            "dice"
        }
        "messageMediaPoll" => {
            out.put("poll", poll::poll(&recent.poll(media), peers));
            "poll"
        }
        "messageMediaGame" => {
            let game = &media["game"];
            let mut about = json!({ "title": game["title"], "description": game["description"], "short_name": game["short_name"], "photo": file::photo(&game["photo"], place) });
            if let Some(found) = file::document(&game["document"], "animation", place) {
                about["animation"] = found;
            }
            out.put("game", about);
            "game"
        }
        "messageMediaInvoice" => {
            out.put("invoice", query::invoice_in(media));
            "invoice"
        }
        "messageMediaWidget" => {
            out.put("widget", query::widget(media));
            "widget"
        }
        "messageMediaStory" => {
            out.put("story", json!({ "chat": peers.chat(chat_id_of(&media["peer"]).unwrap_or(0)), "id": media["id"] }));
            "story"
        }
        "messageMediaGiveaway" => {
            out.put("giveaway", service::giveaway(media, peers));
            "giveaway"
        }
        "messageMediaGiveawayResults" => {
            out.put("giveaway_winners", service::winners(media, peers));
            "giveaway_winners"
        }
        "messageMediaPaidMedia" => {
            out.put("paid_media", file::paid(media, place));
            "paid_media"
        }
        "messageMediaToDo" => {
            out.put("checklist", poll::checklist(media, peers));
            "checklist"
        }
        "messageMediaVideoStream" => {
            out.put("video_stream", json!({ "is_rtmp": media["rtmp_stream"] == true }));
            "video_stream"
        }
        _ => "unsupported",
    };
    out.put("media_type", kind);
    true
}

fn page(page: &Value, place: Place) -> Value {
    let mut out = Out(Map::new());
    out.put("id", page["id"].to_string());
    for name in ["url", "display_url", "type", "site_name", "title", "description", "embed_url", "embed_type", "embed_width", "embed_height", "duration", "author"] {
        out.copy(name, page, name);
    }
    if page["has_large_media"] == true {
        out.put("has_large_media", true);
    }
    if page["photo"]["sizes"].is_array() {
        out.put("photo", file::photo(&page["photo"], place));
    }
    if page["document"]["attributes"].is_array() {
        file::media(&json!({ "_": "messageMediaDocument", "document": page["document"] }), place).into_iter().filter(|(name, _)| *name != "media_type").for_each(|(name, value)| out.put(name, value));
    }
    Value::Object(out.0)
}

fn add_preview(out: &mut Out, message: &Value, place: Place, recent: &mut Recent) {
    let media = &message["media"];
    if media["webpage"]["_"] == "webPage" {
        file::references(media).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
    }
    if ["webPage", "webPagePending", "webPageEmpty"].iter().any(|kind| media["webpage"]["_"] == *kind) {
        out.put("web_page", page(&media["webpage"], place));
    }
    let above = message["invert_media"] == true;
    if media["_"] != "messageMediaWebPage" || !above && !["manual", "force_small_media", "force_large_media"].iter().any(|n| media[*n] == true) {
        return;
    }
    let mut about = Out(Map::new());
    about.copy("url", &media["webpage"], "url");
    for (name, on) in [("prefer_small_media", media["force_small_media"] == true), ("prefer_large_media", media["force_large_media"] == true), ("show_above_text", above)] {
        if on {
            about.put(name, true);
        }
    }
    out.put("link_preview_options", about.0);
}

fn apart(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    file::references(&message["media"]).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
    let mut nameless = message.clone();
    nameless["id"] = 0.into();
    let mut out = convert(&nameless, peers, &mut Recent::default())?;
    out["message_id"] = message["id"].clone();
    Some(out)
}

pub fn scheduled(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    let mut out = apart(message, peers, recent)?;
    out["is_scheduled"] = true.into();
    Some(out)
}

pub fn of_business(update: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    let mut out = apart(&update["message"], peers, recent)?;
    if let Some(reply) = apart(&update["reply_to_message"], peers, recent) {
        out["reply_to_message"] = reply;
    }
    if update["connection_id"].is_string() {
        out["business_connection_id"] = update["connection_id"].clone();
    }
    Some(out)
}

pub fn ephemeral(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    let receiver = message["receiver_id"].as_i64().unwrap_or(0);
    let mut plain = message.clone();
    plain["_"] = "message".into();
    if plain["peer_id"].is_null() {
        plain["peer_id"] = if receiver == peers.me { message["from_id"].clone() } else { json!({ "_": "peerUser", "user_id": receiver }) };
    }
    let mut out = apart(&plain, peers, recent)?;
    out["message_id"] = 0.into();
    out["ephemeral_message_id"] = message["id"].clone();
    out["receiver_user"] = peers.user(receiver);
    if message["top_msg_id"].is_i64() {
        out["message_thread_id"] = message["top_msg_id"].clone();
    }
    Some(out)
}

fn suggested(out: &mut Out, message: &Value) {
    if message["suggested_post"].is_object() {
        let about = &message["suggested_post"];
        let state = if about["accepted"] == true { "approved" } else if about["rejected"] == true { "declined" } else { "pending" };
        let mut info = json!({ "state": state });
        if about["price"].is_object() {
            info["price"] = gift::price_in(&about["price"]);
        }
        if about["schedule_date"].is_i64() {
            info["send_date"] = about["schedule_date"].clone();
        }
        out.put("suggested_post_info", info);
    }
    for (name, there) in [("is_from_offline", ["offline", "offline"]), ("is_paid_post", ["paid_suggested_post_stars", "paid_suggested_post_ton"])] {
        if there.iter().any(|t| message[*t] == true) {
            out.put(name, true);
        }
    }
}

pub fn may_change_quietly(message: &Value, me: i64) -> bool {
    let from = &message["from"];
    let by_bot = from["is_bot"] == true && from["id"] != me || ["via_bot", "sender_business_bot"].iter().any(|name| message[*name].is_object());
    from.is_null() || by_bot || message["location"]["live_period"].is_i64() || message["checklist"].is_object()
}

pub fn convert(message: &Value, peers: &Peers, recent: &mut Recent) -> Option<Value> {
    let chat = chat_id_of(&message["peer_id"])?;
    if message["_"] != "message" && message["_"] != "messageService" {
        return None;
    }
    let place = Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() };
    let mut out = Out(Map::new());
    let mine = message["out"] == true;
    out.copy("message_id", message, "id");
    let sender = chat_id_of(&message["from_id"]).unwrap_or(if mine && message["post"] != true { peers.me } else { chat });
    if sender > 0 {
        out.put("from", peers.user(sender));
    } else {
        out.put("sender_chat", peers.chat(sender));
    }
    out.put("chat", peers.chat(chat));
    out.copy("date", message, "date");
    if mine {
        out.put("outgoing", true);
    }
    if message["mentioned"] == true {
        out.put("is_mentioned", true);
    }
    if let Some(reply) = message.get("reply_to") {
        add_reply(&mut out, reply, chat, peers, place, recent);
    }
    if let Some(topic) = chat_id_of(&message["saved_peer_id"]).filter(|_| chat < 0) {
        let mut about = json!({ "topic_id": topic });
        shapes::who(&mut about, topic, peers, ["user", "chat"]);
        out.put("direct_messages_topic", about);
    }
    if message["_"] == "messageService" {
        add_action(&mut out, message, chat, Some(sender).filter(|id| *id > 0), peers, recent);
    } else {
        if let Some(from) = message.get("fwd_from") {
            out.put("forward_origin", origin(from, peers));
            if message["post"] != true && from["saved_from_peer"].is_object() && from["channel_post"].is_i64() && sender < 0 {
                out.put("is_automatic_forward", true);
            }
        }
        if let Some(bot) = message["via_bot_id"].as_i64() {
            out.put("via_bot", peers.user(bot));
        }
        if let Some(bot) = message["via_business_bot_id"].as_i64() {
            out.put("sender_business_bot", peers.user(bot));
        }
        if let Some(caller) = chat_id_of(&message["guestchat_via_from"]) {
            let (name, about) = if caller > 0 { ("guest_bot_caller_user", peers.user(caller)) } else { ("guest_bot_caller_chat", peers.chat(caller)) };
            out.put(name, about);
        }
        suggested(&mut out, message);
        out.copy("sender_tag", message, "from_rank");
        out.copy("edit_date", message, "edit_date");
        if message["edit_hide"] == true && message["edit_date"].is_i64() {
            out.put("edit_hidden", true);
        }
        if message["noforwards"] == true {
            out.put("has_protected_content", true);
        }
        if let Some(group) = message["grouped_id"].as_i64() {
            out.put("media_group_id", group.to_string());
        }
        out.copy("author_signature", message, "post_author");
        out.copy("sender_boost_count", message, "from_boosts_applied");
        out.copy("paid_star_count", message, "paid_message_stars");
        out.copy("views", message, "views");
        out.copy("forwards", message, "forwards");
        if let Some(effect) = message["effect"].as_i64() {
            out.put("effect_id", effect.to_string());
        }
        if message["rich_message"].is_object() {
            file::files(&message["rich_message"]).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
            out.put("rich_message", blocks::shown(&message["rich_message"], place, peers));
        }
        let with_media = add_media(&mut out, &message["media"], place, peers, recent);
        add_preview(&mut out, message, place, recent);
        if with_media && message["invert_media"] == true {
            out.put("show_caption_above_media", true);
        }
        let (text, entities) = if with_media { ("caption", "caption_entities") } else { ("text", "entities") };
        out.copy(text, message, "message");
        if message["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out.put(entities, from_telegram(&message["entities"], peers));
        }
    }
    button::buttons(&message["reply_markup"]).into_iter().for_each(|(name, value)| out.put(name, value));
    if message["reactions"]["results"].as_array().is_some_and(|r| !r.is_empty()) {
        out.put("reactions", shapes::reactions(&message["reactions"]));
    }
    let out = Value::Object(out.0);
    recent.put(chat, &out);
    Some(out)
}
