// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::widgets;
use crate::accounts::{Account, ApiError};
use crate::files::elsewhere;
use crate::methods::errors::plainly;
use crate::methods::messages::send::{formatted, preview};
use crate::methods::messages::{content, markup, media, rich};
use crate::methods::params::{Files, Params};
use crate::schema::encode::{from_base64, truth};
use crate::text;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{json, Value};
use std::rc::Rc;

const FILES: [(&str, &str, &str); 8] = [
    ("photo", "photo", "image/jpeg"),
    ("gif", "gif", "image/gif"),
    ("mpeg4_gif", "gif", "video/mp4"),
    ("video", "video", "video/mp4"),
    ("audio", "audio", "audio/mpeg"),
    ("voice", "voice", "audio/ogg"),
    ("document", "file", "application/pdf"),
    ("sticker", "sticker", "image/webp"),
];

const MOST_RESULTS: usize = 50;
const CACHE: i64 = 300;

pub fn inline_id(about: &Value) -> Option<String> {
    let int = |name: &str| about[name].as_i64();
    let mut out = (int("dc_id")? as i32).to_le_bytes().to_vec();
    if let Some(owner) = int("owner_id") {
        out.extend(owner.to_le_bytes());
        out.extend((int("id")? as i32).to_le_bytes());
    } else {
        out.extend(int("id")?.to_le_bytes());
    }
    out.extend(int("access_hash")?.to_le_bytes());
    Some(URL_SAFE_NO_PAD.encode(out))
}

pub fn read_inline_id(text: &str) -> Result<(i32, Value), ApiError> {
    let wrong = || ApiError { raw: "400 MESSAGE_ID_INVALID".into(), ..ApiError::bad("invalid inline message identifier specified") };
    let data = from_base64(text).ok_or_else(wrong)?;
    let int = |at: usize| data[at..at + 4].try_into().map(i32::from_le_bytes).unwrap_or_default();
    let long = |at: usize| data[at..at + 8].try_into().map(i64::from_le_bytes).unwrap_or_default();
    match data.len() {
        20 => Ok((int(0), json!({ "_": "inputBotInlineMessageID", "dc_id": int(0), "id": long(4), "access_hash": long(12) }))),
        24 => Ok((int(0), json!({ "_": "inputBotInlineMessageID64", "dc_id": int(0), "owner_id": long(4), "id": int(12), "access_hash": long(16) }))),
        _ => Err(wrong()),
    }
}

pub async fn edit_inline(me: &Rc<Account>, params: &Params, mut ask: Value) -> Result<Value, ApiError> {
    if !me.is_bot {
        return Err(ApiError::bad("inline messages belong to bots"));
    }
    let (dc, id) = read_inline_id(&params.needed("inline_message_id")?)?;
    ask["id"] = id;
    markup::put(me, params, &mut ask)?;
    elsewhere(me, dc, "messages.editInlineBotMessage", &ask).await.map_err(|e| plainly(e, "edit"))
}

pub fn query_id(params: &Params, name: &str) -> Result<i64, ApiError> {
    params.int(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")))
}

pub async fn say(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    me.call(method, &ask).await.map_err(|e| match e.text.rsplit(": ").next() {
        Some("QUERY_ID_INVALID") => ApiError::bad("query is too old and response timeout expired or query ID is invalid").like(&e),
        _ => plainly(e, ""),
    })
}

pub async fn answer_callback(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "query_id": query_id(params, "callback_query_id")?, "cache_time": params.int("cache_time").unwrap_or(0) });
    if params.flag("show_alert") {
        ask["alert"] = true.into();
    }
    for (name, there) in [("text", "message"), ("url", "url")] {
        if let Some(text) = params.whole_text(name) {
            ask[there] = text.into();
        }
    }
    say(me, "messages.setBotCallbackAnswer", ask).await
}

pub fn web(url: &str, mime: &str, size: Option<(i64, i64)>) -> Value {
    let attributes: Vec<Value> = size.map(|(w, h)| json!({ "_": "documentAttributeImageSize", "w": w, "h": h })).into_iter().collect();
    json!({ "_": "inputWebDocument", "url": url, "size": 0, "mime_type": mime, "attributes": attributes })
}

fn words(me: &Account, given: &Params, text_name: &str, entities_name: &str, out: &mut Value) -> Result<(), ApiError> {
    let entities = given.whole(entities_name)?.unwrap_or(Value::Null);
    let (words, spans) = formatted(given.whole_text(text_name).unwrap_or_default(), &given.text("parse_mode").unwrap_or_default(), &entities)?;
    if text_name == "message_text" {
        preview(given, &words, &spans, out)?;
        if words.is_empty() {
            return Err(ApiError::bad("message text is empty").like(&ApiError { raw: "400 MESSAGE_EMPTY".into(), ..ApiError::bad("") }));
        }
    }
    out["message"] = words.into();
    if !spans.is_empty() {
        out["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    Ok(())
}

async fn content(me: &Rc<Account>, given: &Value, kind: &str, whole: &Params) -> Result<Value, ApiError> {
    let about = Params { all: given.as_object().cloned().unwrap_or_default(), ..Params::default() };
    let has = |name: &str| about.get(name).is_some();
    if has("rich_message") {
        let (message, _) = rich::given(me, &given["rich_message"], &Files::default(), &json!("me")).await?;
        return Ok(json!({ "_": "inputBotInlineMessageRichMessage", "rich_message": message }));
    }
    if has("html") || has("widget_id") {
        let mut out = widgets::input(&about, "inputBotInlineMessageWidget")?;
        media::caption(me, &about, &mut out)?;
        return Ok(out);
    }
    if has("message_text") {
        let mut out = json!({ "_": "inputBotInlineMessageText" });
        words(me, &about, "message_text", "entities", &mut out)?;
        if let Some(mut media) = out.as_object_mut().and_then(|o| o.remove("media")) {
            media["_"] = "inputBotInlineMessageMediaWebPage".into();
            for (name, value) in out.as_object().into_iter().flatten().filter(|(name, _)| *name != "_" && *name != "no_webpage") {
                media[name.as_str()] = value.clone();
            }
            return Ok(media);
        }
        return Ok(out);
    }
    let place = if has("latitude") { &about } else { whole };
    let geo = |out: &mut Value| -> Result<(), ApiError> {
        out["geo_point"] = content::point(place)?;
        for (name, there) in [("live_period", "period"), ("heading", "heading"), ("proximity_alert_radius", "proximity_notification_radius")] {
            if let Some(n) = place.int(name).filter(|n| *n > 0) {
                out[there] = n.into();
            }
        }
        Ok(())
    };
    let copy = |from: &Params, names: &[(&str, &str)], out: &mut Value| names.iter().for_each(|(name, there)| out[*there] = from.text(name).unwrap_or_default().into());
    let contact: &Params = if has("phone_number") { &about } else { whole };
    if has("phone_number") || kind == "contact" {
        let mut out = json!({ "_": "inputBotInlineMessageMediaContact" });
        copy(contact, &[("phone_number", "phone_number"), ("first_name", "first_name"), ("last_name", "last_name"), ("vcard", "vcard")], &mut out);
        return Ok(out);
    }
    if has("latitude") && has("address") || !has("latitude") && kind == "venue" {
        let mut out = json!({ "_": "inputBotInlineMessageMediaVenue", "provider": "foursquare" });
        out["geo_point"] = content::point(place)?;
        copy(place, &[("title", "title"), ("address", "address"), ("foursquare_id", "venue_id"), ("foursquare_type", "venue_type")], &mut out);
        return Ok(out);
    }
    if has("latitude") || kind == "location" {
        let mut out = json!({ "_": "inputBotInlineMessageMediaGeo" });
        geo(&mut out)?;
        return Ok(out);
    }
    if kind == "article" {
        return Err(ApiError::bad("input_message_content of an article is empty"));
    }
    let mut out = json!({ "_": "inputBotInlineMessageMediaAuto" });
    words(me, whole, "caption", "caption_entities", &mut out)?;
    if whole.flag("show_caption_above_media") {
        out["invert_media"] = true.into();
    }
    Ok(out)
}

pub async fn result(me: &Rc<Account>, given: Value) -> Result<Value, ApiError> {
    let Value::Object(all) = given else { return Err(ApiError::bad("every result must be an object")) };
    let given = Params { all, ..Params::default() };
    let kind = given.text("type").ok_or_else(|| ApiError::bad("type of a result is empty"))?;
    let inside = given.whole("input_message_content")?.unwrap_or(Value::Null);
    let mut send = content(me, &inside, &kind, &given).await?;
    markup::put(me, &given, &mut send)?;
    let mut out = json!({ "_": "inputBotInlineResult", "id": given.needed("id")?, "type": kind, "send_message": send });
    let size = |a: &str, b: &str| Some((given.int(a).unwrap_or(0), given.int(b).unwrap_or(0)));
    if let Some((_, there, mime)) = FILES.iter().find(|f| f.0 == kind) {
        out["type"] = (*there).into();
        if let Some(id) = given.text(&format!("{kind}_file_id")) {
            let file = media::file_id(me, &id)?;
            let input = file.input(&crate::files::reference(me, &file));
            let photo = kind == "photo";
            out["_"] = if photo { "inputBotInlineResultPhoto" } else { "inputBotInlineResultDocument" }.into();
            out[if photo { "photo" } else { "document" }] = input;
            if photo {
                return Ok(out);
            }
        } else {
            let url = given.needed(&format!("{kind}_url"))?;
            let mime = given.text("mime_type").unwrap_or_else(|| mime.to_string());
            out["content"] = web(&url, &mime, size(&format!("{kind}_width"), &format!("{kind}_height")).filter(|s| s.0 > 0 && s.1 > 0));
            let seconds = given.int(&format!("{kind}_duration")).filter(|n| *n > 0);
            if ["audio", "voice"].contains(&kind.as_str()) {
                let mut about = json!({ "_": "documentAttributeAudio", "duration": seconds.unwrap_or(0), "voice": kind == "voice" });
                for name in ["title", "performer"] {
                    if let Some(text) = given.text(name) {
                        about[name] = text.into();
                    }
                }
                out["content"]["attributes"] = json!([about]);
            }
        }
    }
    for name in ["title", "description"] {
        if let Some(text) = given.whole_text(name) {
            out[name] = text.into();
        }
    }
    if out["_"] == "inputBotInlineResult" {
        if let Some(url) = given.text("url") {
            out["url"] = url.into();
        }
        let thumb = given.text("thumbnail_url").or(given.text("thumb_url"));
        if let Some(url) = thumb.or_else(|| given.text("photo_url").filter(|_| kind == "photo")) {
            let mime = given.text("thumbnail_mime_type").unwrap_or_else(|| "image/jpeg".into());
            out["thumb"] = web(&url, &mime, size("thumbnail_width", "thumbnail_height"));
        }
    }
    Ok(out)
}

pub async fn answer_inline(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(Value::Array(given)) = params.whole("results")? else { return Err(ApiError::bad("results must be a list")) };
    if given.len() > MOST_RESULTS {
        return Err(ApiError { raw: "400 RESULTS_TOO_MUCH".into(), ..ApiError::bad(format!("at most {MOST_RESULTS} results are possible")) });
    }
    let pictures = given.iter().filter(|r| ["photo", "gif", "mpeg4_gif", "video", "sticker"].iter().any(|k| r["type"] == *k)).count();
    let gallery = params.get("is_gallery").and_then(truth).unwrap_or(pictures > 0 && pictures == given.len());
    let mut results = Vec::with_capacity(given.len());
    for one in given {
        results.push(result(me, one).await?);
    }
    let mut ask = json!({ "query_id": query_id(params, "inline_query_id")?, "results": results, "cache_time": params.int("cache_time").unwrap_or(CACHE) });
    for (name, on) in [("private", params.flag("is_personal")), ("gallery", gallery)] {
        if on {
            ask[name] = true.into();
        }
    }
    if let Some(next) = params.whole_text("next_offset") {
        ask["next_offset"] = next.into();
    }
    let button = params.whole("button")?.unwrap_or(Value::Null);
    let words = button["text"].as_str().map(str::to_string).or(params.whole_text("switch_pm_text"));
    if let Some(words) = words {
        match button["web_app"]["url"].as_str() {
            Some(url) => ask["switch_webview"] = json!({ "text": words, "url": url }),
            None => {
                let start = button["start_parameter"].as_str().map(str::to_string).or(params.text("switch_pm_parameter")).unwrap_or_default();
                ask["switch_pm"] = json!({ "text": words, "start_param": start });
            }
        }
    }
    say(me, "messages.setInlineBotResults", ask).await
}
