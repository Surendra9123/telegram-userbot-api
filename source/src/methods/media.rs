// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::{deliver, flags, formatted, friendly, message_of, unknown_number};
use super::text;
use super::Params;
use crate::accounts::{Account, ApiError};
use crate::files::id::FileId;
use crate::files::source::{ending_of, Given};
use crate::files::upload::upload;
use crate::files::{is_old, reference, renew};
use crate::schema::decode::base64_of;
use crate::schema::encode::number;
use crate::{http, util, web};
use serde_json::{json, Value};
use std::future::Future;
use std::rc::Rc;
use tokio::task::JoinSet;

const LIMIT: f64 = 120.0;
const TRIES: usize = 3;
const ROUND: i64 = 384;
const MOST_IN_ALBUM: usize = 10;
const ALBUM: [&str; 4] = ["photo", "video", "audio", "document"];

pub(super) enum Source {
    Known(Box<FileId>),
    New(Given),
}

pub(super) struct Media {
    pub ask: Value,
    pub known: Vec<FileId>,
    pub is_new: bool,
}

pub fn file_id(me: &Account, text: &str) -> Result<FileId, ApiError> {
    let file = FileId::parse(text).ok_or_else(|| ApiError::bad("wrong file identifier/HTTP URL specified"))?;
    if file.place.account != me.id {
        return Err(ApiError::bad("wrong file identifier, it belongs to another account"));
    }
    Ok(file)
}

pub fn small_enough(me: &Account, file: &FileId) -> Result<(), ApiError> {
    if file.size as u64 > me.meter.bytes(crate::config::Limit::DownloadMb) { Err(ApiError::bad("file is too big")) } else { Ok(()) }
}

pub(super) async fn source(me: &Account, params: &Params, field: &str) -> Result<Option<Source>, ApiError> {
    if let Some(given) = params.files.get(field) {
        return Ok(Some(Source::New(given.clone())));
    }
    let Some(text) = params.text(field) else { return Ok(None) };
    let lower = text.get(..8).unwrap_or(&text).to_ascii_lowercase();
    let most = me.meter.bytes(crate::config::Limit::UploadMb);
    Ok(Some(match text.split_once("://") {
        Some(("attach", name)) => Source::New(params.files.get(name).cloned().ok_or_else(|| ApiError::bad(format!("there is no file named {name} in the request")))?),
        Some(("file", _)) if !me.app.cfg().local_files => return Err(ApiError::bad("files of this server cannot be used, upload the file instead")),
        Some(("file", path)) => match Given::local(path, most).await {
            Err(_) if path.contains('%') => Source::New(Given::local(&http::unescaped(path), most).await?),
            other => Source::New(other?),
        },
        Some(_) if lower.starts_with("http://") || lower == "https://" => Source::New(web::fetch(&me.app.trust, &text, me.room()).await?),
        _ => Source::Known(Box::new(file_id(me, &text)?)),
    }))
}

fn attributes(kind: &str, params: &Params, name: &str) -> Vec<Value> {
    let int = |name: &str| params.int(name).unwrap_or(0).max(0);
    let duration = params.get("duration").and_then(|v| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())).unwrap_or(0.0).max(0.0);
    let video = |more: Value| {
        let mut out = json!({ "_": "documentAttributeVideo", "duration": duration, "w": int("width"), "h": int("height") });
        if let (Some(out), Value::Object(more)) = (out.as_object_mut(), more) {
            out.extend(more);
        }
        out
    };
    let mut out = match kind {
        "video" => vec![video(json!({ "supports_streaming": params.flag("supports_streaming") }))],
        "animation" => vec![video(json!({}))],
        "video_note" => {
            let side = params.int("length").filter(|n| *n > 0).unwrap_or(ROUND);
            return vec![video(json!({ "round_message": true, "w": side, "h": side }))];
        }
        "voice" => return vec![json!({ "_": "documentAttributeAudio", "voice": true, "duration": duration as i64 })],
        "audio" => {
            let mut about = json!({ "_": "documentAttributeAudio", "duration": duration as i64 });
            for name in ["title", "performer"] {
                if let Some(text) = params.text(name) {
                    about[name] = text.into();
                }
            }
            vec![about]
        }
        "sticker" => vec![json!({ "_": "documentAttributeSticker", "alt": params.text("emoji").unwrap_or_default(), "stickerset": { "_": "inputStickerSetEmpty" } })],
        _ => Vec::new(),
    };
    out.push(json!({ "_": "documentAttributeFilename", "file_name": name }));
    out
}

fn mime_for(kind: &str, given: &Given) -> String {
    let found = given.mime();
    let (start, usual) = match kind {
        "video" => ("video/", "video/mp4"),
        "video_note" => ("video/mp4", "video/mp4"),
        "audio" => ("audio/", "audio/mpeg"),
        "voice" if ["audio/mpeg", "audio/mp4"].contains(&found.as_str()) => return found,
        "voice" => ("audio/ogg", "audio/ogg"),
        "animation" if found == "image/gif" => return found,
        "animation" => ("video/", "video/mp4"),
        "sticker" if ["video/webm", "application/x-tgsticker"].contains(&found.as_str()) => return found,
        "sticker" => ("image/webp", "image/webp"),
        _ => return found,
    };
    if found.starts_with(start) { found } else { usual.into() }
}

async fn thumbnail(me: &Rc<Account>, params: &Params) -> Result<Option<Value>, ApiError> {
    let name = if params.get("thumbnail").is_some() || params.files.contains_key("thumbnail") { "thumbnail" } else { "thumb" };
    match source(me, params, name).await? {
        Some(Source::New(given)) => upload(me, &given).await.map(Some),
        Some(Source::Known(_)) => Err(ApiError::bad("a thumbnail must be a new file")),
        None => Ok(None),
    }
}

async fn cover(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Option<(Value, Option<FileId>)>, ApiError> {
    Ok(match source(me, params, "cover").await? {
        None => None,
        Some(Source::Known(file)) if file.is_photo() => Some((file.input(&reference(me, &file)), Some(*file))),
        Some(Source::Known(file)) => return Err(ApiError::bad(format!("can't use file of type {} as photo", file.kind()))),
        Some(Source::New(given)) => {
            let media = json!({ "_": "inputMediaUploadedPhoto", "file": upload(me, &given).await? });
            Some((stored(me, chat, media).await?["id"].take(), None))
        }
    })
}

async fn build(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value, in_album: bool) -> Result<Media, ApiError> {
    let found = source(me, params, field).await?.ok_or_else(|| ApiError::bad(format!("there is no {} in the request", kind.replace('_', " "))))?;
    let mut known = Vec::new();
    let is_new = matches!(found, Source::New(_));
    let mut ask = match found {
        Source::Known(file) => {
            if !file.can_be(kind) {
                return Err(ApiError::bad(format!("can't use file of type {} as {kind}", file.kind())));
            }
            let id = file.input(&reference(me, &file));
            known.push(*file);
            json!({ "_": if kind == "photo" { "inputMediaPhoto" } else { "inputMediaDocument" }, "id": id })
        }
        Source::New(given) if kind == "photo" => json!({ "_": "inputMediaUploadedPhoto", "file": upload(me, &given).await? }),
        Source::New(mut given) => {
            let mime = mime_for(kind, &given);
            if given.name.trim().is_empty() {
                let ending = ending_of(&mime);
                given.name = format!("{kind}{}{ending}", if ending.is_empty() { "" } else { "." });
            }
            let (file, thumb) = tokio::try_join!(upload(me, &given), thumbnail(me, params))?;
            let mut out = json!({ "_": "inputMediaUploadedDocument", "file": file, "mime_type": mime, "attributes": attributes(kind, params, &given.name) });
            if let Some(thumb) = thumb {
                out["thumb"] = thumb;
            }
            if in_album || ["video", "video_note"].contains(&kind) {
                out["nosound_video"] = true.into();
            }
            if kind == "document" && (in_album || params.flag("disable_content_type_detection")) {
                out["force_file"] = true.into();
            }
            out
        }
    };
    if kind == "video" {
        if let Some((photo, file)) = cover(me, params, chat).await? {
            ask["video_cover"] = photo;
            known.extend(file);
        }
        if let Some(start) = params.int("start_timestamp").filter(|n| *n > 0) {
            ask["video_timestamp"] = start.into();
        }
    }
    if params.flag("has_spoiler") && ["photo", "video", "animation"].contains(&kind) {
        ask["spoiler"] = true.into();
    }
    Ok(Media { ask, known, is_new })
}

fn replace(value: &mut Value, id: i64, reference: &str) {
    match value {
        Value::Object(all) => {
            if all.get("id").and_then(Value::as_i64) == Some(id) && all.contains_key("file_reference") {
                all.insert("file_reference".into(), reference.into());
            }
            all.values_mut().for_each(|v| replace(v, id, reference));
        }
        Value::Array(all) => all.iter_mut().for_each(|v| replace(v, id, reference)),
        _ => {}
    }
}

async fn renewed(me: &Rc<Account>, ask: &mut Value, known: &[FileId]) -> Result<(), ApiError> {
    for file in known {
        let fresh = renew(me, file).await?;
        replace(ask, file.id, &base64_of(&fresh));
    }
    Ok(())
}

pub(super) async fn stored(me: &Rc<Account>, chat: &Value, media: Value) -> Result<Value, ApiError> {
    let spoiler = media["spoiler"].clone();
    let extras = [("video_cover", media["video_cover"].clone()), ("video_timestamp", media["video_timestamp"].clone())];
    let answer = me.call_within("messages.uploadMedia", &json!({ "peer": chat, "media": media }), LIMIT).await?;
    let (kind, input, found) = match answer["_"].as_str() {
        Some("messageMediaPhoto") => ("inputMediaPhoto", "inputPhoto", &answer["photo"]),
        Some("messageMediaDocument") => ("inputMediaDocument", "inputDocument", &answer["document"]),
        _ => (" ", " ", &Value::Null),
    };
    if !found["id"].is_i64() {
        return Err(ApiError::new(500, "Internal Server Error: Telegram did not keep the file"));
    }
    let id = json!({ "_": input, "id": found["id"], "access_hash": found["access_hash"], "file_reference": found["file_reference"] });
    let mut out = json!({ "_": kind, "id": id });
    if spoiler == true {
        out["spoiler"] = true.into();
    }
    if kind == "inputMediaDocument" {
        extras.into_iter().filter(|(_, v)| !v.is_null()).for_each(|(name, value)| out[name] = value);
    }
    Ok(out)
}

pub(super) fn caption(me: &Account, params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    let entities = params.whole("caption_entities")?.unwrap_or(Value::Null);
    let words = params.whole_text("caption").unwrap_or_default();
    let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
    ask["message"] = words.into();
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    if params.flag("show_caption_above_media") && ask["_"].is_null() {
        ask["invert_media"] = true.into();
    }
    Ok(())
}

fn lost_parts(text: &str) -> bool {
    text.contains("FILE_PART") || text.contains("FILE_ID_INVALID")
}

pub(super) async fn sent(me: &Rc<Account>, params: &Params, ask: Value, what: &str) -> Result<Value, ApiError> {
    let random_id = util::random_id();
    let mut whole = json!({ "peer": params.get("chat_id"), "random_id": random_id, "message": "" });
    flags(params, &mut whole);
    if let (Some(whole), Value::Object(ask)) = (whole.as_object_mut(), ask) {
        whole.extend(ask);
    }
    let answer = deliver(me, params, "messages.sendMedia", &mut whole, LIMIT).await.map_err(|e| friendly(e, what))?;
    message_of(me, &answer, random_id).ok_or_else(unknown_number)
}

pub(super) async fn paid(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let Some(Value::Array(items)) = params.whole("media")? else { return Err(ApiError::bad("media must be a list")) };
    if items.is_empty() || items.len() > MOST_IN_ALBUM {
        return Err(ApiError::bad(format!("paid media must have 1 to {MOST_IN_ALBUM} parts")));
    }
    let mut all = Vec::new();
    for item in items {
        let Value::Object(item) = item else { return Err(ApiError::bad("every part of media must be an object")) };
        let item = Params { all: item, files: params.files.clone() };
        if !item.text("type").is_some_and(|t| t == "photo" || t == "video") {
            return Err(ApiError::bad("type of paid media must be photo or video"));
        }
        all.push(part_of_album(me.clone(), chat.clone(), item).await?.0["media"].take());
    }
    let mut ask = json!({ "media": { "_": "inputMediaPaidMedia", "stars_amount": params.int("star_count").unwrap_or(0), "extended_media": all } });
    if let Some(payload) = params.whole_text("payload") {
        ask["media"]["payload"] = payload.into();
    }
    caption(me, params, &mut ask)?;
    sent(me, params, ask, "paid media").await
}

pub(super) async fn picture(me: &Rc<Account>, params: &Params, field: &str) -> Result<Value, ApiError> {
    match source(me, params, field).await? {
        None => Err(ApiError::bad("there is no photo in the request")),
        Some(Source::New(given)) => Ok(json!({ "_": "inputChatUploadedPhoto", "file": upload(me, &given).await? })),
        Some(Source::Known(file)) if file.is_photo() => {
            let fresh = if file.place.message == 0 && file.place.from == 0 { reference(me, &file) } else { renew(me, &file).await? };
            Ok(json!({ "_": "inputChatPhoto", "id": file.input(&fresh) }))
        }
        Some(Source::Known(file)) => Err(ApiError::bad(format!("can't use file of type {} as photo", file.kind()))),
    }
}

pub async fn one(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let random_id = util::random_id();
    let mut ask = json!({ "peer": chat, "random_id": random_id });
    caption(me, params, &mut ask)?;
    flags(params, &mut ask);
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        deliver(me, params, "messages.sendMedia", &mut ask, LIMIT).await
    };
    let answer = attempt(me, kind, field, params, chat, send).await.map_err(|e| friendly(e, kind))?;
    message_of(me, &answer, random_id).ok_or_else(unknown_number)
}

pub(super) async fn attempt<F, W>(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value, mut send: F) -> Result<Value, ApiError>
where
    F: FnMut(Value) -> W,
    W: Future<Output = Result<Value, ApiError>>,
{
    let mut tries = 0;
    let mut media = build(me, kind, field, params, chat, false).await?;
    loop {
        let e = match send(media.ask.clone()).await {
            Ok(answer) => return Ok(answer),
            Err(e) => e,
        };
        tries += 1;
        if tries < TRIES && is_old(&e.text) && !media.known.is_empty() {
            renewed(me, &mut media.ask, &media.known).await?;
        } else if tries < TRIES && lost_parts(&e.text) && media.is_new {
            media = build(me, kind, field, params, chat, false).await?;
        } else {
            return Err(e);
        }
    }
}

async fn part_of_album(me: Rc<Account>, chat: Value, item: Params) -> Result<(Value, Vec<FileId>), ApiError> {
    let kind = item.text("type").unwrap_or_default();
    if !ALBUM.contains(&kind.as_str()) {
        return Err(ApiError::bad(format!("type of an album part must be one of: {}", ALBUM.join(", "))));
    }
    let mut out = json!({ "_": "inputSingleMedia", "random_id": util::random_id() });
    caption(&me, &item, &mut out)?;
    let mut tries = 0;
    loop {
        let media = build(&me, &kind, "media", &item, &chat, true).await?;
        if !media.is_new {
            out["media"] = media.ask;
            return Ok((out, media.known));
        }
        match stored(&me, &chat, media.ask).await {
            Err(e) if lost_parts(&e.text) && tries < TRIES => tries += 1,
            other => {
                out["media"] = other.map_err(|e| friendly(e, &kind))?;
                return Ok((out, media.known));
            }
        }
    }
}

pub async fn album(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let Some(Value::Array(items)) = params.whole("media")? else { return Err(ApiError::bad("media must be a list")) };
    if items.is_empty() || items.len() > MOST_IN_ALBUM {
        return Err(ApiError::bad(format!("an album must have 1 to {MOST_IN_ALBUM} parts")));
    }
    let above = items.iter().any(|i| i["show_caption_above_media"] == true);
    let mut parts = items.into_iter().map(|item| match item {
        Value::Object(all) => Ok(Params { all, files: params.files.clone() }),
        _ => Err(ApiError::bad("every part of media must be an object")),
    });
    if parts.len() == 1 {
        let mut only = parts.next().unwrap_or_else(|| Ok(Params::default()))?;
        let kind = only.text("type").unwrap_or_default();
        params.all.iter().filter(|(name, _)| *name != "media").for_each(|(name, value)| {
            only.all.entry(name.clone()).or_insert_with(|| value.clone());
        });
        return one(me, &kind, "media", &only, chat).await.map(|m| json!([m]));
    }
    let mut work = JoinSet::new();
    for (i, item) in parts.enumerate() {
        let (me, chat, item) = (me.clone(), chat.clone(), item?);
        work.spawn_local(async move { (i, part_of_album(me, chat, item).await) });
    }
    let mut ready = vec![Value::Null; work.len()];
    let mut known = Vec::new();
    while let Some(done) = work.join_next().await {
        let (i, part) = done.map_err(|_| ApiError::new(500, "Internal Server Error: the upload failed inside the program"))?;
        let (media, files) = part?;
        ready[i] = media;
        known.extend(files);
    }
    let ids: Vec<i64> = ready.iter().filter_map(|p| number(&p["random_id"])).collect();
    let mut ask = json!({ "peer": chat, "multi_media": ready });
    flags(params, &mut ask);
    if above {
        ask["invert_media"] = true.into();
    }
    let mut answer = deliver(me, params, "messages.sendMultiMedia", &mut ask, LIMIT).await;
    if answer.as_ref().is_err_and(|e| is_old(&e.text)) && !known.is_empty() {
        renewed(me, &mut ask, &known).await?;
        answer = deliver(me, params, "messages.sendMultiMedia", &mut ask, LIMIT).await;
    }
    let answer = answer.map_err(|e| friendly(e, "album"))?;
    let sent: Vec<Value> = ids.iter().filter_map(|id| message_of(me, &answer, *id)).collect();
    if sent.is_empty() { Err(unknown_number()) } else { Ok(sent.into()) }
}
