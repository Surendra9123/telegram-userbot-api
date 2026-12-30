// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::history::fetch;
use super::send::{self, deliver, flags, message_of};
use super::{markup, media};
use crate::accounts::{Account, ApiError};
use crate::files::id::FileId;
use crate::files::is_old;
use crate::methods::errors::{friendly, plainly, unknown_number};
use crate::methods::params::{target, Files, Params};
use crate::schema::encode::{number, truth};
use crate::{text, utils};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::rc::Rc;

pub const STYLES: [(&str, &str); 4] = [("primary", "bg_primary"), ("danger", "bg_danger"), ("success", "bg_success"), ("link", "link")];
pub const TEXTS: [(&str, &str, &str); 15] = [
    ("bold", "textBold", ""),
    ("italic", "textItalic", ""),
    ("underline", "textUnderline", ""),
    ("strikethrough", "textStrike", ""),
    ("spoiler", "textSpoiler", ""),
    ("subscript", "textSubscript", ""),
    ("superscript", "textSuperscript", ""),
    ("marked", "textMarked", ""),
    ("code", "textFixed", ""),
    ("mention", "textMention", "username"),
    ("hashtag", "textHashtag", "hashtag"),
    ("cashtag", "textCashtag", "cashtag"),
    ("bot_command", "textBotCommand", "bot_command"),
    ("bank_card_number", "textBankCard", "bank_card_number"),
    ("ton_address", "textTonAddress", "address"),
];

pub const LINKS: [(&str, &str, &str, &str); 3] = [
    ("email_address", "textEmail", "email", "textAutoEmail"),
    ("phone_number", "textPhone", "phone", "textAutoPhone"),
    ("url", "textUrl", "url", "textAutoUrl"),
];

pub const FILES: [(&str, &str, &str, &str); 6] = [
    ("photo", "photo", "pageBlockPhoto", "photo_id"),
    ("video", "video", "pageBlockVideo", "video_id"),
    ("animation", "animation", "pageBlockVideo", "video_id"),
    ("audio", "audio", "pageBlockAudio", "audio_id"),
    ("voice_note", "voice", "pageBlockAudio", "audio_id"),
    ("document", "document", "pageBlockDocument", "document_id"),
];

const DEEPEST: usize = 40;
const HEADINGS: usize = 6;
const MAP: (i64, i64, i64) = (14, 600, 300);
const LIMIT: f64 = 60.0;

#[derive(Default)]
struct Writer {
    ready: VecDeque<Value>,
    photos: Vec<Value>,
    documents: Vec<Value>,
    users: Vec<i64>,
    depth: usize,
}

impl Writer {
    fn deeper<T>(&mut self, inside: impl FnOnce(&mut Self) -> Result<T, ApiError>) -> Result<T, ApiError> {
        if self.depth >= DEEPEST {
            return Err(wrong("the parts are nested too deeply"));
        }
        self.depth += 1;
        let out = inside(self);
        self.depth -= 1;
        out
    }

    fn text(&mut self, given: &Value) -> Result<Value, ApiError> {
        match given {
            Value::Null => Ok(json!({ "_": "textEmpty" })),
            Value::String(text) if text.is_empty() => Ok(json!({ "_": "textEmpty" })),
            Value::String(text) => Ok(json!({ "_": "textPlain", "text": text })),
            Value::Array(all) => {
                let texts = self.deeper(|me| all.iter().map(|t| me.text(t)).collect::<Result<Vec<_>, _>>())?;
                Ok(json!({ "_": "textConcat", "texts": texts }))
            }
            Value::Object(_) => self.deeper(|me| me.formatted(given)),
            _ => Err(wrong("a text must be a string, a list or an object")),
        }
    }

    fn formatted(&mut self, given: &Value) -> Result<Value, ApiError> {
        let kind = given["type"].as_str().ok_or_else(|| wrong("the type of a text is empty"))?;
        if let Some((_, name, found_by_telegram)) = TEXTS.iter().find(|t| t.0 == kind) {
            let text = self.text(&given["text"])?;
            return Ok(if found_by_telegram.is_empty() { json!({ "_": name, "text": text }) } else { text });
        }
        if let Some((_, name, there, _)) = LINKS.iter().find(|l| l.0 == kind) {
            let mut out = json!({ "_": name, "text": self.text(&given["text"])? });
            out[*there] = word(&given[kind]).into();
            if kind == "url" {
                out["webpage_id"] = 0.into();
            }
            return Ok(out);
        }
        let link = |me: &mut Self, name: &str| -> Result<Value, ApiError> { Ok(json!({ "_": "textUrl", "text": me.text(&given["text"])?, "url": format!("#{}", word(&given[name])), "webpage_id": 0 })) };
        Ok(match kind {
            "date_time" => {
                let mut out = text::date_parts(&word(&given["unix_time"]), &word(&given["date_time_format"])).map_err(|e| wrong(&e))?;
                out["_"] = "textDate".into();
                out["text"] = self.text(&given["text"])?;
                out
            }
            "text_mention" => {
                let id = number(&given["user"]["id"]).ok_or_else(|| wrong("the user of a mention is empty"))?;
                if !self.users.contains(&id) {
                    self.users.push(id);
                }
                json!({ "_": "textMentionName", "text": self.text(&given["text"])?, "user_id": id })
            }
            "custom_emoji" => json!({ "_": "textCustomEmoji", "document_id": number(&given["custom_emoji_id"]).ok_or_else(|| wrong("custom_emoji_id is wrong"))?, "alt": word(&given["alternative_text"]) }),
            "mathematical_expression" => json!({ "_": "textMath", "source": word(&given["expression"]) }),
            "button" => self.button("textButton", &given["button"])?,
            "anchor" => json!({ "_": "textAnchor", "text": { "_": "textEmpty" }, "name": word(&given["name"]) }),
            "reference" => json!({ "_": "textAnchor", "text": self.text(&given["text"])?, "name": word(&given["name"]) }),
            "anchor_link" => link(self, "anchor_name")?,
            "reference_link" => link(self, "reference_name")?,
            _ => return Err(wrong(&format!("unknown type of a text: {kind}"))),
        })
    }

    fn button(&mut self, name: &str, given: &Value) -> Result<Value, ApiError> {
        let mut out = json!({ "_": name, "text": self.text(&given["text"])?, "type": markup::action(given)? });
        if let Some(style) = given["style"].as_str().filter(|s| !s.is_empty()) {
            let (_, there) = STYLES.iter().find(|s| s.0 == style).ok_or_else(|| wrong("style of a button must be primary, danger, success or link"))?;
            out["style"] = json!({ "_": "richButtonStyle" });
            out["style"][*there] = true.into();
        }
        Ok(out)
    }

    fn caption(&mut self, given: &Value) -> Result<Value, ApiError> {
        let (text, credit) = if given.is_object() && given["type"].is_null() { (&given["text"], &given["credit"]) } else { (given, &Value::Null) };
        Ok(json!({ "_": "pageCaption", "text": self.text(text)?, "credit": self.text(credit)? }))
    }

    fn blocks(&mut self, given: &Value) -> Result<Value, ApiError> {
        match given {
            Value::Array(all) => self.deeper(|me| all.iter().map(|b| me.block(b)).collect::<Result<Vec<_>, _>>().map(Value::from)),
            Value::Null => Ok(json!([])),
            _ => Err(wrong("blocks must be a list")),
        }
    }

    fn item(&mut self, given: &Value, ordered: bool) -> Result<Value, ApiError> {
        let mut out = json!({ "_": if ordered { "pageListOrderedItemBlocks" } else { "pageListItemBlocks" }, "blocks": self.blocks(&given["blocks"])? });
        for (name, there) in [("has_checkbox", "checkbox"), ("is_checked", "checked")] {
            if yes(&given[name]) {
                out[there] = true.into();
            }
        }
        if ordered {
            if let Some(value) = number(&given["value"]) {
                out["value"] = value.into();
            }
            if let Some(kind) = given["type"].as_str() {
                out["type"] = kind.into();
            }
        }
        Ok(out)
    }

    fn cell(&mut self, given: &Value) -> Result<Value, ApiError> {
        let mut out = json!({ "_": "pageTableCell" });
        if !given["text"].is_null() {
            out["text"] = self.text(&given["text"])?;
        }
        let (align, valign) = (given["align"].as_str().unwrap_or("left"), given["valign"].as_str().unwrap_or("top"));
        let known = ["left", "center", "right"].contains(&align) && ["top", "middle", "bottom"].contains(&valign);
        known.then_some(()).ok_or_else(|| wrong("align must be left, center or right, and valign top, middle or bottom"))?;
        let flags = [
            ("header", yes(&given["is_header"])),
            ("align_center", align == "center"),
            ("align_right", align == "right"),
            ("valign_middle", valign == "middle"),
            ("valign_bottom", valign == "bottom"),
        ];
        for (name, _) in flags.into_iter().filter(|f| f.1) {
            out[name] = true.into();
        }
        for name in ["colspan", "rowspan"] {
            if let Some(n) = number(&given[name]).filter(|n| *n > 1) {
                out[name] = n.into();
            }
        }
        Ok(out)
    }

    fn file(&mut self, kind: &str, given: &Value) -> Result<Value, ApiError> {
        let (_, _, name, there) = FILES.iter().find(|f| f.0 == kind).ok_or_else(|| wrong("unknown media"))?;
        let input = self.ready.pop_front().ok_or_else(|| wrong(&format!("the {kind} of a block is empty")))?;
        let mut out = json!({ "_": name, "caption": self.caption(&given["caption"])? });
        out[*there] = input["id"].clone();
        if yes(&given[kind]["has_spoiler"]) || yes(&given["has_spoiler"]) {
            out["spoiler"] = true.into();
        }
        if kind == "animation" {
            (out["autoplay"], out["loop"]) = (true.into(), true.into());
        }
        let all = if kind == "photo" { &mut self.photos } else { &mut self.documents };
        if !all.iter().any(|known| known["id"] == input["id"]) {
            all.push(input);
        }
        Ok(out)
    }

    fn block(&mut self, given: &Value) -> Result<Value, ApiError> {
        if let Value::String(_) = given {
            return Ok(json!({ "_": "pageBlockParagraph", "text": self.text(given)? }));
        }
        let kind = given["type"].as_str().ok_or_else(|| wrong("the type of a block is empty"))?;
        Ok(match kind {
            "paragraph" => json!({ "_": "pageBlockParagraph", "text": self.text(&given["text"])? }),
            "heading" => {
                let size = number(&given["size"]).unwrap_or(1).clamp(1, HEADINGS as i64);
                json!({ "_": format!("pageBlockHeading{size}"), "text": self.text(&given["text"])? })
            }
            "pre" => json!({ "_": "pageBlockPreformatted", "text": self.text(&given["text"])?, "language": word(&given["language"]) }),
            "footer" => json!({ "_": "pageBlockFooter", "text": self.text(&given["text"])? }),
            "divider" => json!({ "_": "pageBlockDivider" }),
            "mathematical_expression" => json!({ "_": "pageBlockMath", "source": word(&given["expression"]) }),
            "anchor" => json!({ "_": "pageBlockAnchor", "name": word(&given["name"]) }),
            "list" => {
                let items = &given["items"];
                let ordered = list(items).any(|i| !i["value"].is_null() || !i["type"].is_null());
                let items = self.deeper(|me| list(items).map(|i| me.item(i, ordered)).collect::<Result<Vec<_>, _>>())?;
                json!({ "_": if ordered { "pageBlockOrderedList" } else { "pageBlockList" }, "items": items })
            }
            "blockquote" | "expandable_blockquote" => {
                let blocks = if given["blocks"].is_null() { json!([{ "_": "pageBlockParagraph", "text": self.text(&given["text"])? }]) } else { self.blocks(&given["blocks"])? };
                let mut out = json!({ "_": "pageBlockBlockquoteBlocks", "blocks": blocks, "caption": self.text(&given["credit"])? });
                if kind == "expandable_blockquote" {
                    out["collapsed"] = true.into();
                }
                out
            }
            "pullquote" => json!({ "_": "pageBlockPullquote", "text": self.text(&given["text"])?, "caption": self.text(&given["credit"])? }),
            "collage" => json!({ "_": "pageBlockCollage", "items": self.blocks(&given["blocks"])?, "caption": self.caption(&given["caption"])? }),
            "slideshow" => json!({ "_": "pageBlockSlideshow", "items": self.blocks(&given["blocks"])?, "caption": self.caption(&given["caption"])? }),
            "table" => {
                let rows = given["cells"].as_array().ok_or_else(|| wrong("cells of a table must be a list of rows"))?;
                let row = |me: &mut Self, row: &Value| Ok(json!({ "_": "pageTableRow", "cells": list(row).map(|c| me.cell(c)).collect::<Result<Vec<_>, ApiError>>()? }));
                let rows = self.deeper(|me| rows.iter().map(|r| row(me, r)).collect::<Result<Vec<_>, ApiError>>())?;
                let mut out = json!({ "_": "pageBlockTable", "title": self.text(&given["caption"])?, "rows": rows });
                for (name, there) in [("is_bordered", "bordered"), ("is_striped", "striped"), ("is_compact", "compact")] {
                    if yes(&given[name]) {
                        out[there] = true.into();
                    }
                }
                out
            }
            "details" => {
                let mut out = json!({ "_": "pageBlockDetails", "title": self.text(&given["summary"])?, "blocks": self.blocks(&given["blocks"])? });
                if yes(&given["is_open"]) {
                    out["open"] = true.into();
                }
                out
            }
            "map" => {
                let place = &given["location"];
                let real = |name: &str| place[name].as_f64().or_else(|| place[name].as_str()?.parse().ok()).ok_or_else(|| wrong("the location of a map is empty"));
                let int = |name: &str, usual: i64| number(&given[name]).filter(|n| *n > 0).unwrap_or(usual);
                let geo = json!({ "_": "inputGeoPoint", "lat": real("latitude")?, "long": real("longitude")? });
                json!({ "_": "inputPageBlockMap", "geo": geo, "zoom": int("zoom", MAP.0), "w": int("width", MAP.1), "h": int("height", MAP.2), "caption": self.caption(&given["caption"])? })
            }
            "buttons" => {
                let buttons = list(&given["buttons"]).map(|b| self.button("pageButton", b)).collect::<Result<Vec<_>, _>>()?;
                let mut out = json!({ "_": "pageBlockButtonRow", "buttons": buttons });
                match given["align"].as_str() {
                    Some(align @ ("left" | "center" | "right")) => out[format!("align_{align}")] = true.into(),
                    None => {}
                    _ => return Err(wrong("align must be left, center or right")),
                }
                out
            }
            "thinking" => json!({ "_": "pageBlockThinking", "text": self.text(&given["text"])? }),
            other => self.file(other, given)?,
        })
    }
}

fn wrong(what: &str) -> ApiError {
    ApiError::bad(format!("can't parse the rich message: {what}"))
}

fn yes(value: &Value) -> bool {
    truth(value).unwrap_or(false)
}

pub fn word(value: &Value) -> String {
    value.as_str().map(str::to_string).or_else(|| number(value).map(|n| n.to_string())).unwrap_or_default()
}

pub fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn files_in<'a>(blocks: &'a Value, out: &mut Vec<(&'static str, &'a Value)>, depth: usize) {
    for block in list(blocks).filter(|_| depth < DEEPEST) {
        if let Some((name, kind, ..)) = FILES.iter().find(|f| block["type"] == f.0) {
            if block[*name].is_object() {
                out.push((kind, &block[*name]));
            }
        }
        for inside in list(&block["items"]) {
            files_in(&inside["blocks"], out, depth + 1);
        }
        files_in(&block["blocks"], out, depth + 1);
    }
}

async fn kept(me: &Rc<Account>, kind: &str, item: &Value, files: &Files, chat: &Value, known: &mut Vec<FileId>) -> Result<Value, ApiError> {
    let item = Params { all: item.as_object().cloned().unwrap_or_default(), files: files.clone() };
    media::kept(me, kind, "media", &item, chat, known).await
}

pub async fn given(me: &Rc<Account>, about: &Value, files: &Files, chat: &Value) -> Result<(Value, Vec<FileId>), ApiError> {
    let mut known = Vec::new();
    let text_in = ["html", "markdown"].into_iter().filter(|n| about[*n].is_string()).collect::<Vec<_>>();
    let has_blocks = about["blocks"].is_array();
    if text_in.len() + has_blocks as usize != 1 {
        return Err(wrong("exactly one of html, markdown and blocks is needed"));
    }
    let mut out = if let Some(name) = text_in.first() {
        let mut out = json!({ "_": if *name == "html" { "inputRichMessageHTML" } else { "inputRichMessageMarkdown" } });
        out[*name] = about[*name].clone();
        let mut ready = Vec::new();
        for one in list(&about["media"]) {
            let given = one["media"]["type"].as_str().unwrap_or("");
            let (_, kind, ..) = FILES.iter().find(|f| f.0 == given || f.1 == given).ok_or_else(|| wrong("the type of a media is unknown"))?;
            let input = kept(me, kind, &one["media"], files, chat, &mut known).await?;
            let (name, there) = if *kind == "photo" { ("inputRichFilePhoto", "photo") } else { ("inputRichFileDocument", "document") };
            let mut file = json!({ "_": name, "id": word(&one["id"]) });
            file[there] = input;
            ready.push(file);
        }
        if !ready.is_empty() {
            out["files"] = ready.into();
        }
        out
    } else {
        let mut writer = Writer::default();
        let mut wanted = Vec::new();
        files_in(&about["blocks"], &mut wanted, 0);
        for (kind, item) in wanted {
            writer.ready.push_back(kept(me, kind, item, files, chat, &mut known).await?);
        }
        let mut out = json!({ "_": "inputRichMessage", "blocks": writer.blocks(&about["blocks"])? });
        for (name, all) in [("photos", Value::from(writer.photos)), ("documents", writer.documents.into()), ("users", writer.users.into())] {
            if all.as_array().is_some_and(|all| !all.is_empty()) {
                out[name] = all;
            }
        }
        for user in list(&out["users"]).cloned().collect::<Vec<_>>() {
            me.find_chat(&user).await?;
        }
        out
    };
    for (name, there) in [("is_rtl", "rtl"), ("skip_entity_detection", "noautolink")] {
        if yes(&about[name]) {
            out[there] = true.into();
        }
    }
    Ok((out, known))
}

pub async fn in_params(me: &Rc<Account>, params: &Params, chat: &Value) -> Result<(Value, Vec<FileId>), ApiError> {
    let about = params.whole("rich_message")?.filter(Value::is_object).ok_or_else(|| ApiError::bad("rich_message must be an object"))?;
    given(me, &about, &params.files, chat).await
}

pub fn quote(me: &Account, given: &Value) -> Result<Vec<Value>, ApiError> {
    let mut writer = Writer::default();
    let texts = list(given).map(|t| writer.text(t)).collect::<Result<Vec<_>, _>>()?;
    let peers = me.peers.borrow();
    if writer.users.iter().all(|id| peers.is_open(*id)) { Ok(texts) } else { Err(ApiError::bad("user not found")) }
}

pub async fn message(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = send::chat(me, params)?;
    me.find_chat(chat).await?;
    let (rich, known) = in_params(me, params, chat).await?;
    let random_id = utils::random_id();
    let mut ask = json!({ "peer": chat, "message": "", "random_id": random_id, "rich_message": rich });
    flags(params, &mut ask);
    let mut answer = deliver(me, params, "messages.sendMessage", &mut ask, LIMIT).await;
    if answer.as_ref().is_err_and(|e| is_old(&e.text)) && !known.is_empty() {
        media::renewed(me, &mut ask, &known).await?;
        answer = deliver(me, params, "messages.sendMessage", &mut ask, LIMIT).await;
    }
    message_of(me, &answer.map_err(|e| friendly(e, "text"))?, random_id).ok_or_else(unknown_number)
}

pub async fn draft(me: &Rc<Account>, params: &Params, is_rich: bool) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let id = params.int("draft_id").filter(|n| *n != 0).ok_or_else(|| ApiError::bad("draft_id must be a number other than 0"))?;
    let mut action = if is_rich {
        json!({ "_": "inputSendMessageRichMessageDraftAction", "rich_message": in_params(me, params, &chat.into()).await?.0 })
    } else {
        let entities = params.whole("entities")?.unwrap_or(Value::Null);
        let (words, spans) = send::formatted(params.whole_text("text").unwrap_or_default(), &params.text("parse_mode").unwrap_or_default(), &entities)?;
        json!({ "_": "sendMessageTextDraftAction", "text": { "_": "textWithEntities", "text": words, "entities": text::to_telegram(&spans, &me.peers.borrow()) } })
    };
    action["random_id"] = id.into();
    for name in ["can_stop", "keep_on_stop"] {
        if params.flag(name) {
            action[name] = true.into();
        }
    }
    let mut ask = json!({ "peer": chat, "action": action });
    if let Some(thread) = params.int("message_thread_id") {
        ask["top_msg_id"] = thread.into();
    }
    me.call("messages.setTyping", &ask).await.map_err(|e| plainly(e, "")).map(|_| true.into())
}

pub async fn whole(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = (target(me, params, "chat_id").await?, params.message_id()?);
    let answer = me.call("messages.getRichMessage", &json!({ "peer": chat, "id": id })).await.map_err(|e| plainly(e, ""))?;
    let found = list(&answer["messages"]).find(|m| m["id"] == id).cloned();
    let found = match found {
        Some(found) => Some(found),
        None => fetch(me, chat, &[id]).await?.pop(),
    };
    found.and_then(|m| me.message(&m)).ok_or_else(|| ApiError::bad("message not found"))
}
