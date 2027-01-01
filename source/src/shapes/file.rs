// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::rounded;
use crate::constants::files::{FROM_EMOJI, FROM_SET, THUMB_SIDE};
use crate::constants::formats::LIVE_PHOTO_FIELDS;
use crate::files::id::{FileId, Place};
use crate::files::source::{ending_in, ending_of};
use crate::methods::table::picked;
use crate::schema::encode::from_base64;
use serde_json::{json, Map, Value};

pub fn attribute<'a>(document: &'a Value, name: &str) -> Option<&'a Value> {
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
            put("duration", rounded(&video["duration"]));
            put("width", rounded(&frame["w"]));
            put("height", rounded(&frame["h"]));
            if kind == "video" {
                put("supports_streaming", if video["supports_streaming"] == true { true.into() } else { Value::Null });
                put("codec", video["video_codec"].clone());
            }
        }
        "video_note" => {
            put("duration", rounded(&video["duration"]));
            put("length", rounded(&video["w"]));
        }
        "audio" | "voice" => {
            put("duration", rounded(&audio["duration"]));
            put("performer", audio["performer"].clone());
            put("title", audio["title"].clone());
            put("waveform", audio["waveform"].clone());
        }
        "sticker" => {
            let emoji = attribute(document, "documentAttributeCustomEmoji");
            let about = emoji.or_else(|| attribute(document, "documentAttributeSticker")).unwrap_or(&none);
            put("type", if emoji.is_some() { "custom_emoji" } else if about["mask"] == true { "mask" } else { "regular" }.into());
            put("width", rounded(&frame["w"]));
            put("height", rounded(&frame["h"]));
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
    if !["video_note", "voice"].contains(&kind) {
        put("file_name", name.into());
    }
    put("thumbnail", thumbnail(document, place).unwrap_or(Value::Null));
    Some(Value::Object(out))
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

fn referenced(media: &Value) -> Option<(i64, Vec<u8>)> {
    Some((media["id"].as_i64()?, from_base64(media["file_reference"].as_str()?)?))
}

pub fn references(media: &Value) -> Vec<(i64, Vec<u8>)> {
    let page = &media["webpage"];
    let parts = [&media["photo"], &media["document"], &media["video_cover"], &media["video"], &page["photo"], &page["document"]];
    parts.into_iter().filter_map(referenced).collect()
}

pub fn files(rich: &Value) -> Vec<(i64, Vec<u8>)> {
    ["photos", "documents"].iter().flat_map(|n| rich[*n].as_array().into_iter().flatten()).filter_map(referenced).collect()
}

pub fn media(media: &Value, place: Place) -> Vec<(&'static str, Value)> {
    let mut out = Vec::new();
    let kind = match media["_"].as_str() {
        Some("messageMediaPhoto") => {
            let sizes = photo(&media["photo"], place);
            let moving = document(&media["video"], "video", place).filter(|_| media["live_photo"] == true);
            let is_live = moving.is_some();
            if let Some(found) = moving {
                let mut out_of_it = picked(&found, &LIVE_PHOTO_FIELDS);
                out_of_it["photo"] = sizes.clone();
                out.push(("live_photo", out_of_it));
            }
            if sizes.as_array().is_some_and(|s| !s.is_empty()) {
                out.push(("photo", sizes));
            }
            if is_live { "live_photo" } else { "photo" }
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

pub fn sticker_in(about: &Value, set: Option<&Value>, account: i64) -> Option<Value> {
    let number = |name: &str| set.and_then(|s| s[name].as_i64()).unwrap_or(0);
    let place = Place { account, chat: number("id"), message: number("access_hash"), from: if set.is_some() { FROM_SET } else { FROM_EMOJI } };
    let mut out = document(about, "sticker", place)?;
    if let Some(name) = set.map(|s| s["short_name"].clone()).filter(Value::is_string) {
        out["set_name"] = name;
    }
    Some(out)
}

pub fn sticker(document: &Value, account: i64) -> Option<Value> {
    let set = ["documentAttributeSticker", "documentAttributeCustomEmoji"].iter().find_map(|name| attribute(document, name)).map(|a| &a["stickerset"]);
    sticker_in(document, set.filter(|s| s["_"] == "inputStickerSetID"), account)
}
