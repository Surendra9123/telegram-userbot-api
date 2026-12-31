// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::send::{deliver, flags, formatted, message_of, messages_of};
use crate::accounts::{Account, ApiError};
use crate::constants::formats::ALBUM_KINDS;
use crate::constants::methods::{MEDIA_TRIES, MOST_IN_ALBUM, UPLOAD_LIMIT, VIDEO_NOTE_SIDE};
use crate::constants::telegram::VIEW_ONCE;
use crate::constants::texts::{FILE_ERRORS, REFUSED_LINKS};
use crate::files::id::FileId;
use crate::files::source::{ending_of, Given, Source};
use crate::files::upload::{forget, shared, upload};
use crate::files::{is_old, reference, renew};
use crate::methods::bots::business;
use crate::methods::errors::{friendly, unknown_number};
use crate::methods::params::Params;
use crate::schema::decode::base64_of;
use crate::schema::encode::number;
use crate::server::http;
use crate::text;
use crate::utils::{self, web};
use serde_json::{json, Value};
use std::future::Future;
use std::rc::Rc;
use tokio::task::JoinSet;

pub struct Media {
    pub ask: Value,
    pub known: Vec<FileId>,
    pub is_new: bool,
    is_link: bool,
    began: f64,
}

pub fn file_id(me: &Account, text: &str) -> Result<FileId, ApiError> {
    let mut file = FileId::parse(text).ok_or_else(|| ApiError::bad("wrong file identifier/HTTP URL specified"))?;
    if file.place.account == 0 {
        file.place.account = me.id;
    }
    if file.place.account != me.id {
        return Err(ApiError::bad("wrong file identifier; it belongs to another account."));
    }
    Ok(file)
}

pub fn wanted(me: &Account, params: &Params) -> Result<FileId, ApiError> {
    let file = file_id(me, &params.text("file_id").ok_or_else(|| ApiError::bad("file_id not specified"))?)?;
    small_enough(me, &file).map(|()| file)
}

pub fn about(me: &Account, params: &Params) -> Result<Value, ApiError> {
    let file = wanted(me, params)?;
    let mut out = json!({ "file_id": file.text(), "file_unique_id": file.unique(), "file_path": file.path() });
    if file.size > 0 {
        out["file_size"] = file.size.into();
    }
    Ok(out)
}

pub fn small_enough(me: &Account, file: &FileId) -> Result<(), ApiError> {
    if file.size as u64 > me.meter.bytes(crate::config::Limit::DownloadMb) { Err(ApiError::bad("file is too big")) } else { Ok(()) }
}

pub async fn source(me: &Account, params: &Params, field: &str) -> Result<Option<Source>, ApiError> {
    if let Some(given) = params.files.given.get(field) {
        return Ok(Some(Source::New(given.clone())));
    }
    let Some(text) = params.text(field) else { return Ok(None) };
    let lower = text.get(..8).unwrap_or(&text).to_ascii_lowercase();
    let most = me.meter.bytes(crate::config::Limit::UploadMb);
    Ok(Some(match text.split_once("://") {
        Some(("attach", name)) => Source::New(params.files.given.get(name).cloned().ok_or_else(|| ApiError::bad(format!("there is no file named {name} in the request.")))?),
        Some(("file", _)) if !me.app.cfg().local_files => return Err(ApiError::bad("files of this server cannot be used; upload the file instead.")),
        Some(("file", path)) => match Given::local(path, most).await {
            Err(_) if path.contains('%') => Source::New(Given::local(&http::unescaped(path), most).await?),
            other => Source::New(other?),
        },
        Some(_) if lower.starts_with("http://") || lower == "https://" => Source::New(web::fetch(&me.app.trust, &text, me.room()).await?),
        Some(("upload", _)) => Source::New(Given::sent(&text).ok_or_else(|| ApiError::bad("the address of the uploaded file is wrong."))?),
        _ => Source::Known(Box::new(file_id(me, &text)?)),
    }))
}

pub fn has(params: &Params, field: &str) -> bool {
    params.get(field).is_some() || params.files.given.contains_key(field)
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
        "animation" => vec![video(json!({})), json!({ "_": "documentAttributeAnimated" })],
        "video_note" => {
            let side = params.int("length").filter(|n| *n > 0).unwrap_or(VIDEO_NOTE_SIDE);
            return vec![video(json!({ "round_message": true, "w": side, "h": side }))];
        }
        "voice" => {
            let mut about = json!({ "_": "documentAttributeAudio", "voice": true, "duration": duration as i64 });
            if let Some(waveform) = params.text("waveform") {
                about["waveform"] = waveform.into();
            }
            return vec![about];
        }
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
    let name = if params.get("thumbnail").is_some() || params.files.given.contains_key("thumbnail") { "thumbnail" } else { "thumb" };
    match source(me, params, name).await? {
        Some(Source::New(given)) => shared(me, &given, None).await.map(Some),
        Some(Source::Known(_)) => Err(ApiError::bad("a thumbnail must be a new file.")),
        None => Ok(None),
    }
}

async fn cover(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Option<(Value, Option<FileId>)>, ApiError> {
    Ok(match source(me, params, "cover").await? {
        None => None,
        Some(Source::Known(file)) if file.is_photo() => Some((file.input(&reference(me, &file)), Some(*file))),
        Some(Source::Known(file)) => return Err(ApiError::bad(format!("can't use file of type {} as photo", file.kind()))),
        Some(Source::New(given)) => {
            let media = json!({ "_": "inputMediaUploadedPhoto", "file": upload(me, &given, None).await? });
            Some((stored(me, chat, media).await?["id"].take(), None))
        }
    })
}

fn spoiled(ask: &mut Value, params: &Params) {
    if params.flag("has_spoiler") {
        ask["spoiler"] = true.into();
    }
    if let Some(seconds) = params.int("ttl_seconds").filter(|n| *n > 0).or(params.flag("view_once").then_some(VIEW_ONCE)) {
        ask["ttl_seconds"] = seconds.into();
    }
}

async fn live(me: &Rc<Account>, field: &str, params: &Params, chat: &Value) -> Result<Media, ApiError> {
    let missing = |what: &str| ApiError::bad(format!("there is no {what} in the request"));
    let mut media = Media { ask: json!({}), known: Vec::new(), is_new: false, is_link: false, began: utils::now() };
    let video = match source(me, params, field).await?.ok_or_else(|| missing("live photo"))? {
        Source::Known(file) if file.can_be("video") => {
            let id = file.input(&reference(me, &file));
            media.known.push(*file);
            id
        }
        Source::Known(file) => return Err(ApiError::bad(format!("can't use file of type {} as live photo", file.kind()))),
        Source::New(given) => {
            let about = attributes("video", params, if given.name.trim().is_empty() { "live.mp4" } else { &given.name });
            let whole = json!({ "_": "inputMediaUploadedDocument", "file": upload(me, &given, params.watch()).await?, "mime_type": mime_for("video", &given), "attributes": about, "nosound_video": true });
            stored(me, chat, whole).await?["id"].take()
        }
    };
    media.ask = match source(me, params, "photo").await?.ok_or_else(|| missing("photo"))? {
        Source::Known(file) if file.is_photo() => {
            let id = file.input(&reference(me, &file));
            media.known.push(*file);
            json!({ "_": "inputMediaPhoto", "id": id })
        }
        Source::Known(file) => return Err(ApiError::bad(format!("can't use file of type {} as photo", file.kind()))),
        Source::New(given) => {
            media.is_new = true;
            json!({ "_": "inputMediaUploadedPhoto", "file": upload(me, &given, params.watch()).await? })
        }
    };
    media.ask["live_photo"] = true.into();
    media.ask["video"] = video;
    spoiled(&mut media.ask, params);
    Ok(media)
}

fn link(params: &Params, field: &str) -> Option<String> {
    let text = params.text(field).filter(|_| !params.files.given.contains_key(field))?;
    web::is_outside(&text).then_some(text)
}

fn is_old_upload(me: &Account, media: &Media, e: &ApiError) -> bool {
    if !media.is_new || !FILE_ERRORS.iter().any(|part| e.text.contains(part)) {
        return false;
    }
    let used: Vec<i64> = ["file", "thumb"].iter().filter_map(|name| media.ask[*name]["id"].as_i64()).collect();
    forget(me, &used, media.began)
}

fn is_refused(me: &Account, media: &Media, e: &ApiError) -> bool {
    let is_refused = media.is_link && REFUSED_LINKS.iter().any(|part| e.text.contains(part));
    if is_refused {
        crate::debug!("[{}] Telegram cannot use the link to a picture ({}); it is loaded here.", me.id, utils::unended(&e.text));
    }
    is_refused
}

async fn build(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value, in_album: bool, by_link: bool) -> Result<Media, ApiError> {
    let began = utils::now();
    if kind == "live_photo" {
        return live(me, field, params, chat).await;
    }
    if let Some(url) = link(params, field).filter(|_| by_link && kind == "photo") {
        let mut ask = json!({ "_": "inputMediaPhotoExternal", "url": url });
        spoiled(&mut ask, params);
        return Ok(Media { ask, known: Vec::new(), is_new: true, is_link: true, began });
    }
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
        Source::New(given) if kind == "photo" => json!({ "_": "inputMediaUploadedPhoto", "file": shared(me, &given, params.watch()).await? }),
        Source::New(mut given) => {
            if let Some(name) = params.text("file_name").filter(|n| !n.trim().is_empty()) {
                given.name = name;
            }
            let mime = mime_for(kind, &given);
            if given.name.trim().is_empty() {
                let ending = ending_of(&mime);
                given.name = format!("{kind}{}{ending}", if ending.is_empty() { "" } else { "." });
            }
            let (file, thumb) = tokio::try_join!(shared(me, &given, params.watch()), thumbnail(me, params))?;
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
    if ["photo", "video", "animation", "video_note", "voice"].contains(&kind) {
        spoiled(&mut ask, params);
    }
    Ok(Media { ask, known, is_new, is_link: false, began })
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

pub async fn renewed(me: &Rc<Account>, ask: &mut Value, known: &[FileId]) -> Result<(), ApiError> {
    for file in known {
        let fresh = renew(me, file).await?;
        replace(ask, file.id, &base64_of(&fresh));
    }
    Ok(())
}

pub async fn stored(me: &Rc<Account>, chat: &Value, media: Value) -> Result<Value, ApiError> {
    let spoiler = media["spoiler"].clone();
    let extras = ["video_cover", "video_timestamp", "live_photo", "video", "ttl_seconds"].map(|name| (name, media[name].clone()));
    let place = if chat.is_null() { json!("me") } else { chat.clone() };
    let mut ask = json!({ "peer": place, "media": media });
    if let Some(link) = business::here() {
        ask["business_connection_id"] = link.id.into();
    }
    let answer = me.call_within("messages.uploadMedia", &ask, UPLOAD_LIMIT).await?;
    let (kind, input, found) = match answer["_"].as_str() {
        Some("messageMediaPhoto") => ("inputMediaPhoto", "inputPhoto", &answer["photo"]),
        Some("messageMediaDocument") => ("inputMediaDocument", "inputDocument", &answer["document"]),
        _ => (" ", " ", &Value::Null),
    };
    if !found["id"].is_i64() {
        return Err(ApiError::new(500, "Internal Server Error: Telegram did not keep the file."));
    }
    let id = json!({ "_": input, "id": found["id"], "access_hash": found["access_hash"], "file_reference": found["file_reference"] });
    let mut out = json!({ "_": kind, "id": id });
    if spoiler == true {
        out["spoiler"] = true.into();
    }
    extras.into_iter().filter(|(_, v)| !v.is_null()).for_each(|(name, value)| out[name] = value);
    Ok(out)
}

pub fn caption(me: &Account, params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    let entities = params.whole("caption_entities")?.unwrap_or(Value::Null);
    let words = params.whole_text("caption").unwrap_or_default();
    let (words, spans) = formatted(words, &params.text("parse_mode").unwrap_or_default(), &entities)?;
    ask["message"] = words.into();
    if !spans.is_empty() {
        ask["entities"] = text::to_telegram(&spans, &me.peers.borrow());
    }
    if params.flag("show_caption_above_media") && ask["_"] != "inputSingleMedia" {
        ask["invert_media"] = true.into();
    }
    Ok(())
}

pub async fn kept(me: &Rc<Account>, kind: &str, field: &str, item: &Params, chat: &Value, known: &mut Vec<FileId>) -> Result<Value, ApiError> {
    let (mut tries, mut by_link) = (0, true);
    loop {
        let mut media = build(me, kind, field, item, chat, false, by_link).await?;
        if !media.is_new {
            known.append(&mut media.known);
            return Ok(media.ask["id"].take());
        }
        match stored(me, chat, media.ask.clone()).await {
            Err(e) if is_refused(me, &media, &e) => by_link = false,
            Err(e) if again(me, &media, &e) && tries < MEDIA_TRIES => tries += 1,
            other => return other.map(|mut m| m["id"].take()).map_err(|e| friendly(e, kind)),
        }
    }
}

fn again(me: &Account, media: &Media, e: &ApiError) -> bool {
    let is_old = is_old_upload(me, media, e);
    is_old || media.is_new && ["FILE_PART", "FILE_ID_INVALID"].iter().any(|part| e.text.contains(part))
}

pub async fn sent(me: &Rc<Account>, params: &Params, ask: Value, what: &str) -> Result<Value, ApiError> {
    sent_with(me, params, "messages.sendMedia", ask, what).await
}

pub async fn sent_with(me: &Rc<Account>, params: &Params, method: &str, ask: Value, what: &str) -> Result<Value, ApiError> {
    let random_id = utils::random_id();
    let mut whole = json!({ "peer": params.get("chat_id"), "random_id": random_id, "message": "" });
    flags(params, &mut whole);
    if let (Some(whole), Value::Object(ask)) = (whole.as_object_mut(), ask) {
        whole.extend(ask);
    }
    let answer = deliver(me, params, method, &mut whole, UPLOAD_LIMIT).await.map_err(|e| friendly(e, what))?;
    message_of(me, &answer, random_id).ok_or_else(unknown_number)
}

pub async fn paid(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let Some(Value::Array(items)) = params.whole("media")? else { return Err(ApiError::bad("media must be a list.")) };
    if items.is_empty() || items.len() > MOST_IN_ALBUM {
        return Err(ApiError::bad(format!("paid media must have 1 to {MOST_IN_ALBUM} parts.")));
    }
    let mut all = Vec::new();
    for item in items {
        let Value::Object(item) = item else { return Err(ApiError::bad("every part of media must be an object.")) };
        let item = Params { all: item, files: params.files.clone() };
        if !item.text("type").is_some_and(|t| t == "photo" || t == "video") {
            return Err(ApiError::bad("type of paid media must be photo or video."));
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

pub async fn picture(me: &Rc<Account>, params: &Params, field: &str) -> Result<Value, ApiError> {
    if has(params, "animation") {
        let Some(Source::New(video)) = source(me, params, "animation").await? else { return Err(ApiError::bad("the animation of a profile photo must be a new file.")) };
        return Ok(json!({ "_": "inputChatUploadedPhoto", "video": upload(me, &video, params.watch()).await?, "video_start_ts": params.real("main_frame_timestamp").unwrap_or(0.0) }));
    }
    match source(me, params, field).await? {
        None => Err(ApiError::bad("there is no photo in the request")),
        Some(Source::New(given)) => Ok(json!({ "_": "inputChatUploadedPhoto", "file": upload(me, &given, params.watch()).await? })),
        Some(Source::Known(file)) if file.is_photo() => {
            let fresh = if file.place.message == 0 && file.place.from == 0 { reference(me, &file) } else { renew(me, &file).await? };
            Ok(json!({ "_": "inputChatPhoto", "id": file.input(&fresh) }))
        }
        Some(Source::Known(file)) => Err(ApiError::bad(format!("can't use file of type {} as photo", file.kind()))),
    }
}

pub async fn one(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let random_id = utils::random_id();
    let mut ask = json!({ "peer": chat, "random_id": random_id });
    caption(me, params, &mut ask)?;
    flags(params, &mut ask);
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        deliver(me, params, "messages.sendMedia", &mut ask, UPLOAD_LIMIT).await
    };
    let answer = attempt(me, kind, field, params, chat, true, send).await.map_err(|e| friendly(e, kind))?;
    let sent = message_of(me, &answer, random_id).ok_or_else(unknown_number)?;
    if kind == "animation" && params.flag("unsave") {
        if let Some(file) = sent["animation"]["file_id"].as_str().and_then(FileId::parse) {
            let _ = me.call("messages.saveGif", &json!({ "id": file.input(&reference(me, &file)), "unsave": true })).await;
        }
    }
    Ok(sent)
}

pub async fn attempt<F, W>(me: &Rc<Account>, kind: &str, field: &str, params: &Params, chat: &Value, by_link: bool, mut send: F) -> Result<Value, ApiError>
where
    F: FnMut(Value) -> W,
    W: Future<Output = Result<Value, ApiError>>,
{
    let mut tries = 0;
    let mut media = build(me, kind, field, params, chat, false, by_link).await?;
    loop {
        params.files.watch.check()?;
        let e = match send(media.ask.clone()).await {
            Ok(answer) => return Ok(answer),
            Err(e) => e,
        };
        if is_refused(me, &media, &e) {
            media = build(me, kind, field, params, chat, false, false).await?;
            continue;
        }
        tries += 1;
        if tries < MEDIA_TRIES && is_old(&e.text) && !media.known.is_empty() {
            renewed(me, &mut media.ask, &media.known).await?;
        } else if again(me, &media, &e) && tries < MEDIA_TRIES {
            media = build(me, kind, field, params, chat, false, false).await?;
        } else {
            return Err(e);
        }
    }
}

async fn part_of_album(me: Rc<Account>, chat: Value, item: Params) -> Result<(Value, Vec<FileId>), ApiError> {
    let kind = item.text("type").unwrap_or_default();
    if !ALBUM_KINDS.contains(&kind.as_str()) {
        return Err(ApiError::bad(format!("type of an album part must be one of: {}.", ALBUM_KINDS.join(", "))));
    }
    let mut out = json!({ "_": "inputSingleMedia", "random_id": utils::random_id() });
    caption(&me, &item, &mut out)?;
    let (mut tries, mut by_link) = (0, true);
    loop {
        let media = build(&me, &kind, "media", &item, &chat, true, by_link).await?;
        if !media.is_new {
            out["media"] = media.ask;
            return Ok((out, media.known));
        }
        match stored(&me, &chat, media.ask.clone()).await {
            Err(e) if is_refused(&me, &media, &e) => by_link = false,
            Err(e) if again(&me, &media, &e) && tries < MEDIA_TRIES => tries += 1,
            other => {
                out["media"] = other.map_err(|e| friendly(e, &kind))?;
                return Ok((out, media.known));
            }
        }
    }
}

pub async fn album(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<Value, ApiError> {
    let Some(Value::Array(items)) = params.whole("media")? else { return Err(ApiError::bad("media must be a list.")) };
    if items.is_empty() || items.len() > MOST_IN_ALBUM {
        return Err(ApiError::bad(format!("an album must have 1 to {MOST_IN_ALBUM} parts.")));
    }
    let above = params.flag("show_caption_above_media") || items.iter().any(|i| i["show_caption_above_media"] == true);
    let mut parts = items.into_iter().map(|item| match item {
        Value::Object(all) => Ok(Params { all, files: params.files.clone() }),
        _ => Err(ApiError::bad("every part of media must be an object.")),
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
        let (me, chat, item, link) = (me.clone(), chat.clone(), item?, business::here());
        work.spawn_local(async move { (i, business::keep(link, part_of_album(me, chat, item)).await) });
    }
    let mut ready = vec![Value::Null; work.len()];
    let mut known = Vec::new();
    while let Some(done) = work.join_next().await {
        let (i, part) = done.map_err(|_| ApiError::new(500, "Internal Server Error: the upload failed inside the program."))?;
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
    params.files.watch.check()?;
    let mut answer = deliver(me, params, "messages.sendMultiMedia", &mut ask, UPLOAD_LIMIT).await;
    if answer.as_ref().is_err_and(|e| is_old(&e.text)) && !known.is_empty() {
        renewed(me, &mut ask, &known).await?;
        answer = deliver(me, params, "messages.sendMultiMedia", &mut ask, UPLOAD_LIMIT).await;
    }
    let answer = answer.map_err(|e| friendly(e, "album"))?;
    let sent = messages_of(me, &answer, &ids);
    if sent.is_empty() { Err(unknown_number()) } else { Ok(sent.into()) }
}
