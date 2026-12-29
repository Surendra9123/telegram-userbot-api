// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::message::Recent;
use super::text::from_telegram;
use crate::accounts::peers::{chat_id_of, Peers};
use crate::files::id::{FileId, Place, FROM_STORY};
use crate::files::source::{ending_in, ending_of};
use crate::schema::encode::from_base64;
use serde_json::{json, Map, Value};

const THUMB_SIDE: i64 = 320;

fn attribute<'a>(document: &'a Value, name: &str) -> Option<&'a Value> {
    document["attributes"].as_array()?.iter().find(|a| a["_"] == name)
}

fn size_of(size: &Value) -> Option<(i64, i64, i64)> {
    let bytes = match size["_"].as_str()? {
        "photoSize" => size["size"].as_i64()?,
        "photoCachedSize" => from_base64(size["bytes"].as_str()?)?.len() as i64,
        "photoSizeProgressive" => size["sizes"].as_array()?.iter().filter_map(Value::as_i64).max()?,
        _ => return None,
    };
    Some((size["w"].as_i64()?, size["h"].as_i64()?, bytes))
}

fn named(file: &FileId) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("file_id".into(), file.text().into());
    out.insert("file_unique_id".into(), file.unique().into());
    if file.size > 0 {
        out.insert("file_size".into(), file.size.into());
    }
    out
}

fn sizes(media: &Value, list: &str, kind: &str, place: Place) -> Vec<(i64, i64, Value)> {
    let all = media[list].as_array().into_iter().flatten().filter_map(|size| {
        let (width, height, bytes) = size_of(size)?;
        let mut out = named(&FileId::new(media, kind, size["type"].as_str()?, bytes, "jpg", place)?);
        out.insert("width".into(), width.into());
        out.insert("height".into(), height.into());
        Some((width, height, Value::Object(out)))
    });
    let mut all: Vec<_> = all.collect();
    all.sort_by_key(|s| s.0.saturating_mul(s.1));
    all
}

pub fn photo(photo: &Value, place: Place) -> Value {
    sizes(photo, "sizes", "photo", place).into_iter().map(|s| s.2).collect()
}

fn thumbnail(document: &Value, place: Place) -> Option<Value> {
    let mut all = sizes(document, "thumbs", "thumbnail", place);
    let fits = all.iter().rposition(|s| s.0.max(s.1) <= THUMB_SIDE).unwrap_or(0);
    (fits < all.len()).then(|| all.swap_remove(fits).2)
}

pub fn kind_of(document: &Value) -> &'static str {
    let has = |name: &str, flag: &str| attribute(document, name).is_some_and(|a| flag.is_empty() || a[flag] == true);
    match () {
        _ if has("documentAttributeSticker", "") || has("documentAttributeCustomEmoji", "") => "sticker",
        _ if has("documentAttributeAnimated", "") => "animation",
        _ if has("documentAttributeVideo", "round_message") => "video_note",
        _ if has("documentAttributeVideo", "") => "video",
        _ if has("documentAttributeAudio", "voice") => "voice",
        _ if has("documentAttributeAudio", "") => "audio",
        _ => "document",
    }
}

fn number(value: &Value) -> Value {
    value.as_f64().map_or(0, |n| n.round() as i64).into()
}

pub fn document(document: &Value, kind: &str, place: Place) -> Option<Value> {
    let mime = document["mime_type"].as_str().unwrap_or("");
    let name = attribute(document, "documentAttributeFilename").and_then(|a| a["file_name"].as_str()).unwrap_or("");
    let ending = match (kind, ending_in(name)) {
        ("voice", _) if mime == "audio/ogg" => "oga".to_string(),
        (_, ending) if !ending.is_empty() => ending,
        _ => ending_of(mime).to_string(),
    };
    let file = FileId::new(document, kind, "", document["size"].as_i64().unwrap_or(0), &ending, place)?;
    let none = Value::Null;
    let video = attribute(document, "documentAttributeVideo").unwrap_or(&none);
    let audio = attribute(document, "documentAttributeAudio").unwrap_or(&none);
    let image = attribute(document, "documentAttributeImageSize").unwrap_or(&none);
    let frame = if video.is_null() { image } else { video };
    let mut out = named(&file);
    let mut put = |name: &str, value: Value| {
        if !value.is_null() && value != "" {
            out.insert(name.into(), value);
        }
    };
    match kind {
        "video" | "animation" => {
            put("duration", number(&video["duration"]));
            put("width", number(&frame["w"]));
            put("height", number(&frame["h"]));
        }
        "video_note" => {
            put("duration", number(&video["duration"]));
            put("length", number(&video["w"]));
        }
        "audio" | "voice" => {
            put("duration", number(&audio["duration"]));
            put("performer", audio["performer"].clone());
            put("title", audio["title"].clone());
        }
        "sticker" => {
            let emoji = attribute(document, "documentAttributeCustomEmoji");
            let about = emoji.or_else(|| attribute(document, "documentAttributeSticker")).unwrap_or(&none);
            put("type", if emoji.is_some() { "custom_emoji" } else if about["mask"] == true { "mask" } else { "regular" }.into());
            put("width", number(&frame["w"]));
            put("height", number(&frame["h"]));
            put("is_animated", (mime == "application/x-tgsticker").into());
            put("is_video", (mime == "video/webm").into());
            put("emoji", about["alt"].clone());
            put("set_name", about["stickerset"]["short_name"].clone());
            if emoji.is_some() {
                put("custom_emoji_id", file.id.to_string().into());
            }
        }
        _ => {}
    }
    if !["video_note", "sticker"].contains(&kind) {
        put("mime_type", mime.into());
    }
    if !["video_note", "sticker", "voice"].contains(&kind) {
        put("file_name", name.into());
    }
    put("thumbnail", thumbnail(document, place).unwrap_or(Value::Null));
    Some(Value::Object(out))
}

fn words(out: &mut Map<String, Value>, name: &str, entities: &str, from: &Value, peers: &Peers) {
    out.insert(name.into(), from["text"].clone());
    if from["entities"].as_array().is_some_and(|l| !l.is_empty()) {
        out.insert(entities.into(), from_telegram(&from["entities"], peers));
    }
}

pub fn poll(media: &Value, peers: &Peers) -> Value {
    let (poll, results) = (&media["poll"], &media["results"]);
    let yes = |name: &str| poll[name] == true;
    let mut out = Map::new();
    out.insert("id".into(), poll["id"].to_string().into());
    words(&mut out, "question", "question_entities", &poll["question"], peers);
    let votes = |option: &Value| results["results"].as_array().and_then(|all| all.iter().find(|r| r["option"] == *option));
    let (mut options, mut chosen, mut correct) = (Vec::new(), Vec::new(), Vec::new());
    for (i, answer) in poll["answers"].as_array().into_iter().flatten().enumerate() {
        let mut option = Map::new();
        option.insert("persistent_id".into(), answer["option"].clone());
        words(&mut option, "text", "text_entities", &answer["text"], peers);
        let found = votes(&answer["option"]);
        option.insert("voter_count".into(), found.and_then(|r| r["voters"].as_i64()).unwrap_or(0).into());
        if found.is_some_and(|r| r["chosen"] == true) {
            chosen.push(i);
        }
        if found.is_some_and(|r| r["correct"] == true) {
            correct.push(i);
        }
        options.push(Value::Object(option));
    }
    let mut put = |name: &str, value: Value| {
        if !value.is_null() {
            out.insert(name.into(), value);
        }
    };
    put("options", options.into());
    put("total_voter_count", results["total_voters"].as_i64().unwrap_or(0).into());
    put("is_closed", yes("closed").into());
    put("is_anonymous", (!yes("public_voters")).into());
    put("type", if yes("quiz") { "quiz" } else { "regular" }.into());
    put("allows_multiple_answers", yes("multiple_choice").into());
    put("allows_revoting", (!yes("revoting_disabled")).into());
    put("members_only", yes("subscribers_only").into());
    put("country_codes", poll["countries_iso2"].clone());
    if !correct.is_empty() {
        put("correct_option_ids", correct.into());
    }
    if !chosen.is_empty() {
        put("chosen_option_ids", chosen.into());
    }
    if results["solution"].as_str().is_some_and(|s| !s.is_empty()) {
        put("explanation", results["solution"].clone());
        put("explanation_entities", from_telegram(&results["solution_entities"], peers));
    }
    put("open_period", poll["close_period"].clone());
    put("close_date", poll["close_date"].clone());
    Value::Object(out)
}

pub fn checklist(media: &Value, peers: &Peers) -> Value {
    let list = &media["todo"];
    let done = |id: &Value| media["completions"].as_array().and_then(|all| all.iter().find(|c| c["id"] == *id));
    let tasks = list["list"].as_array().into_iter().flatten().map(|item| {
        let mut out = Map::new();
        out.insert("id".into(), item["id"].clone());
        words(&mut out, "text", "text_entities", &item["title"], peers);
        if let Some(done) = done(&item["id"]) {
            match chat_id_of(&done["completed_by"]) {
                Some(id) if id > 0 => out.insert("completed_by_user".into(), peers.user(id)),
                Some(id) => out.insert("completed_by_chat".into(), peers.chat(id)),
                None => None,
            };
            out.insert("completion_date".into(), done["date"].clone());
        }
        Value::Object(out)
    });
    let tasks: Vec<Value> = tasks.collect();
    let mut out = Map::new();
    words(&mut out, "title", "title_entities", &list["title"], peers);
    out.insert("tasks".into(), tasks.into());
    for (name, there) in [("others_can_add_tasks", "others_can_append"), ("others_can_mark_tasks_as_done", "others_can_complete")] {
        if list[there] == true {
            out.insert(name.into(), true.into());
        }
    }
    Value::Object(out)
}

pub fn paid(paid: &Value, place: Place) -> Value {
    let one = |item: &Value| {
        if item["_"] == "messageExtendedMedia" {
            let found = media(&item["media"], place);
            let kind = found.iter().find(|(name, _)| *name == "media_type").map_or(Value::Null, |k| k.1.clone());
            let mut out = json!({ "type": kind });
            found.into_iter().filter(|(name, _)| ["photo", "video"].contains(name)).for_each(|(name, value)| out[name] = value);
            return out;
        }
        let mut out = json!({ "type": "preview" });
        for (name, there) in [("width", "w"), ("height", "h"), ("duration", "video_duration")] {
            if item[there].is_i64() {
                out[name] = item[there].clone();
            }
        }
        out
    };
    json!({ "star_count": paid["stars_amount"], "paid_media": paid["extended_media"].as_array().into_iter().flatten().map(one).collect::<Vec<_>>() })
}

pub fn who(out: &mut Value, id: i64, peers: &Peers, names: [&str; 2]) {
    if id > 0 {
        out[names[0]] = peers.user(id);
    } else if id < 0 {
        out[names[1]] = peers.chat(id);
    }
}

pub fn status(out: &mut Value, status: &Value) {
    out["status"] = match status["_"].as_str().unwrap_or("") {
        "userStatusOnline" => {
            out["next_offline_date"] = status["expires"].clone();
            "online"
        }
        "userStatusOffline" => {
            out["last_online_date"] = status["was_online"].clone();
            "offline"
        }
        "userStatusRecently" => "recently",
        "userStatusLastWeek" => "last_week",
        "userStatusLastMonth" => "last_month",
        _ => "long_ago",
    }
    .into();
}

pub fn story(item: &Value, chat: i64, peers: &Peers, recent: &mut Recent) -> Value {
    let mut out = json!({ "story_id": item["id"], "chat": peers.chat(chat) });
    for (name, there) in [("date", "date"), ("expire_date", "expire_date")] {
        if item[there].is_i64() {
            out[name] = item[there].clone();
        }
    }
    let flags = [
        ("outgoing", item["out"] == true),
        ("is_deleted", item["_"] == "storyItemDeleted"),
        ("is_skipped", item["_"] == "storyItemSkipped"),
        ("is_pinned", item["pinned"] == true),
        ("is_edited", item["edited"] == true),
        ("is_for_close_friends", item["close_friends"] == true),
        ("has_protected_content", item["noforwards"] == true),
    ];
    for (name, _) in flags.into_iter().filter(|f| f.1) {
        out[name] = true.into();
    }
    if item["_"] != "storyItem" {
        return out;
    }
    if let Some(from) = chat_id_of(&item["from_id"]) {
        who(&mut out, from, peers, ["from", "sender_chat"]);
    }
    references(&item["media"]).into_iter().for_each(|(id, reference)| recent.learn(id, reference));
    let place = Place { account: peers.me, chat, message: item["id"].as_i64().unwrap_or(0), from: FROM_STORY };
    media(&item["media"], place).into_iter().for_each(|(name, value)| out[name] = value);
    if item["caption"].as_str().is_some_and(|c| !c.is_empty()) {
        out["caption"] = item["caption"].clone();
        if item["entities"].as_array().is_some_and(|l| !l.is_empty()) {
            out["caption_entities"] = from_telegram(&item["entities"], peers);
        }
    }
    let views = &item["views"];
    for (name, there) in [("views", "views_count"), ("forwards", "forwards_count"), ("reaction_count", "reactions_count")] {
        if views[there].is_i64() {
            out[name] = views[there].clone();
        }
    }
    if views["reactions"].is_array() {
        out["reactions"] = reactions(&json!({ "results": views["reactions"] }));
    }
    if item["sent_reaction"].is_object() {
        out["my_reaction"] = reaction(&item["sent_reaction"]);
    }
    out
}

pub fn reaction(reaction: &Value) -> Value {
    match reaction["_"].as_str() {
        Some("reactionEmoji") => json!({ "type": "emoji", "emoji": reaction["emoticon"] }),
        Some("reactionCustomEmoji") => json!({ "type": "custom_emoji", "custom_emoji_id": reaction["document_id"].to_string() }),
        _ => json!({ "type": "paid" }),
    }
}

pub fn reactions(all: &Value) -> Value {
    let one = |r: &Value| {
        let mut out = json!({ "type": reaction(&r["reaction"]), "total_count": r["count"] });
        if r["chosen_order"].is_i64() {
            out["is_chosen"] = true.into();
        }
        out
    };
    all["results"].as_array().into_iter().flatten().map(one).collect()
}

fn style(button: &Value, out: &mut Value) {
    let style = &button["style"];
    for (name, there) in [("primary", "bg_primary"), ("danger", "bg_danger"), ("success", "bg_success")] {
        if style[there] == true {
            out["style"] = name.into();
        }
    }
    if let Some(icon) = style["icon"].as_i64() {
        out["icon_custom_emoji_id"] = icon.to_string().into();
    }
}

fn button(button: &Value) -> Value {
    let about = &button["type"];
    let mut out = json!({ "text": button["text"] });
    match about["_"].as_str().unwrap_or("") {
        "inlineButtonTypeUrl" => out["url"] = about["url"].clone(),
        "inlineButtonTypeUrlAuth" => out["login_url"] = json!({ "url": about["url"] }),
        "inlineButtonTypeWebView" => out["web_app"] = json!({ "url": about["url"] }),
        "inlineButtonTypeCallback" => match about["data"].as_str().and_then(from_base64).and_then(|d| String::from_utf8(d).ok()) {
            Some(text) => out["callback_data"] = text.into(),
            None => out["callback_data_base64"] = about["data"].clone(),
        },
        "inlineButtonTypeGame" => out["callback_game"] = json!({}),
        "inlineButtonTypeBuy" => out["pay"] = true.into(),
        "inlineButtonTypeSwitchInline" => out[if about["same_peer"] == true { "switch_inline_query_current_chat" } else { "switch_inline_query" }] = about["query"].clone(),
        "inlineButtonTypeUserProfile" => out["url"] = format!("tg://user?id={}", about["user_id"]).into(),
        "inlineButtonTypeCopy" => out["copy_text"] = json!({ "text": about["copy_text"] }),
        "buttonTypeRequestPhone" => out["request_contact"] = true.into(),
        "buttonTypeRequestGeoLocation" => out["request_location"] = true.into(),
        "buttonTypeSimpleWebView" => out["web_app"] = json!({ "url": about["url"] }),
        _ => {}
    }
    style(button, &mut out);
    out
}

pub fn buttons(markup: &Value) -> Option<(&'static str, Value)> {
    let (name, list) = match markup["_"].as_str()? {
        "replyInlineMarkup" => ("reply_markup", "inline_keyboard"),
        "replyKeyboardMarkup" => ("reply_keyboard", "keyboard"),
        _ => return None,
    };
    let row = |row: &Value| row["buttons"].as_array().into_iter().flatten().map(button).collect::<Value>();
    let mut out = json!({});
    out[list] = markup["rows"].as_array().into_iter().flatten().map(row).collect();
    Some((name, out))
}

pub fn references(media: &Value) -> Vec<(i64, Vec<u8>)> {
    let parts = [&media["photo"], &media["document"], &media["video_cover"], &media["video"]];
    parts.iter().filter_map(|m| Some((m["id"].as_i64()?, from_base64(m["file_reference"].as_str()?)?))).collect()
}

pub fn media(media: &Value, place: Place) -> Vec<(&'static str, Value)> {
    let mut out = Vec::new();
    let kind = match media["_"].as_str() {
        Some("messageMediaPhoto") => {
            let sizes = photo(&media["photo"], place);
            if sizes.as_array().is_some_and(|s| !s.is_empty()) {
                out.push(("photo", sizes));
            }
            "photo"
        }
        Some("messageMediaDocument") => {
            let kind = kind_of(&media["document"]);
            if let Some(mut found) = document(&media["document"], kind, place) {
                if kind == "animation" {
                    out.push(("document", found.clone()));
                }
                if kind == "video" && media["video_cover"].is_object() {
                    found["cover"] = photo(&media["video_cover"], place);
                }
                if kind == "video" && media["video_timestamp"].is_i64() {
                    found["start_timestamp"] = media["video_timestamp"].clone();
                }
                out.push((kind, found));
            }
            kind
        }
        _ => return out,
    };
    if media["spoiler"] == true {
        out.push(("has_media_spoiler", json!(true)));
    }
    out.push(("media_type", kind.into()));
    out
}
