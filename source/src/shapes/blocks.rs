// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{button, file};
use crate::accounts::peers::Peers;
use crate::files::id::Place;
use crate::methods::messages::rich::{list, word, FILES, LINKS, STYLES, TEXTS};
use crate::text;
use serde_json::{json, Value};
use std::collections::HashSet;

pub struct Reader<'a> {
    photos: &'a Value,
    documents: &'a Value,
    place: Place,
    peers: &'a Peers,
    named: HashSet<&'a str>,
}

impl Reader<'_> {
    fn text(&self, text: &Value) -> Value {
        let name = text["_"].as_str().unwrap_or("");
        let inside = || self.text(&text["text"]);
        if let Some((kind, _, field)) = TEXTS.iter().find(|t| t.1 == name) {
            let mut out = json!({ "type": kind, "text": inside() });
            if !field.is_empty() {
                let words = plain(&out["text"]);
                out[*field] = words.strip_prefix(['@', '#', '$', '/']).unwrap_or(&words).into();
            }
            return out;
        }
        if let Some((kind, .., auto)) = LINKS.iter().find(|l| l.3 == name || l.1 == name && l.0 != "url") {
            let mut out = json!({ "type": kind, "text": inside() });
            out[*kind] = if *auto == name { plain(&out["text"]).into() } else { text[if *kind == "email_address" { "email" } else { "phone" }].clone() };
            return out;
        }
        match name {
            "textPlain" => text["text"].clone(),
            "textConcat" => list(&text["texts"]).map(|t| self.text(t)).collect(),
            "textUrl" => match text["url"].as_str().and_then(|u| u.strip_prefix('#')) {
                Some(there) if self.named.contains(there) => json!({ "type": "reference_link", "text": inside(), "reference_name": there }),
                Some(there) => json!({ "type": "anchor_link", "text": inside(), "anchor_name": there }),
                None => json!({ "type": "url", "text": inside(), "url": text["url"] }),
            },
            "textMentionName" => json!({ "type": "text_mention", "text": inside(), "user": self.peers.user(text["user_id"].as_i64().unwrap_or(0)) }),
            "textDate" => json!({ "type": "date_time", "text": inside(), "unix_time": text["date"], "date_time_format": text::date_format(text) }),
            "textCustomEmoji" => json!({ "type": "custom_emoji", "custom_emoji_id": text["document_id"].to_string(), "alternative_text": text["alt"] }),
            "textMath" => json!({ "type": "mathematical_expression", "expression": text["source"] }),
            "textButton" => json!({ "type": "button", "button": self.button(text) }),
            "textAnchor" if text["text"]["_"] == "textEmpty" => json!({ "type": "anchor", "name": text["name"] }),
            "textAnchor" => json!({ "type": "reference", "text": inside(), "name": text["name"] }),
            "textDiff" => json!({ "type": "diff", "text": inside(), "old_text": self.text(&text["old_text"]) }),
            _ => "".into(),
        }
    }

    fn button(&self, button: &Value) -> Value {
        let mut out = json!({ "text": self.text(&button["text"]) });
        button::action(&button["type"], &mut out);
        if let Some((style, _)) = STYLES.iter().find(|s| button["style"][s.1] == true) {
            out["style"] = (*style).into();
        }
        out
    }

    fn put(&self, out: &mut Value, name: &str, text: &Value) {
        if text.is_object() && text["_"] != "textEmpty" {
            out[name] = self.text(text);
        }
    }

    fn caption(&self, out: &mut Value, caption: &Value) {
        if ["text", "credit"].iter().any(|n| caption[*n].is_object() && caption[*n]["_"] != "textEmpty") {
            let mut whole = json!({ "text": self.text(&caption["text"]) });
            self.put(&mut whole, "credit", &caption["credit"]);
            out["caption"] = whole;
        }
    }

    fn blocks(&self, blocks: &Value) -> Value {
        list(blocks).map(|b| self.block(b)).collect()
    }

    fn items(&self, about: &Value) -> Value {
        let ordered = about["_"] == "pageBlockOrderedList";
        let step = if about["reversed"] == true { -1 } else { 1 };
        let count = about["items"].as_array().map_or(0, Vec::len) as i64;
        let mut next = about["start"].as_i64().unwrap_or(if step < 0 { count } else { 1 });
        let one = |item: &Value| {
            let blocks = if item["blocks"].is_array() { self.blocks(&item["blocks"]) } else { json!([{ "type": "paragraph", "text": self.text(&item["text"]) }]) };
            let mut out = json!({ "label": "•", "blocks": blocks });
            for (name, there) in [("has_checkbox", "checkbox"), ("is_checked", "checked")] {
                if item[there] == true {
                    out[name] = true.into();
                }
            }
            if ordered {
                let value = item["value"].as_i64().unwrap_or(next);
                next = value + step;
                let kind = item["type"].as_str().or(about["type"].as_str()).unwrap_or("1");
                out["label"] = item["num"].as_str().filter(|n| !n.is_empty() && item["value"].is_null()).map_or_else(|| label(value, kind), str::to_string).into();
                (out["value"], out["type"]) = (value.into(), kind.into());
            }
            out
        };
        list(&about["items"]).map(one).collect()
    }

    fn cell(&self, cell: &Value) -> Value {
        let has = |name: &str| cell[name] == true;
        let align = if has("align_center") { "center" } else if has("align_right") { "right" } else { "left" };
        let valign = if has("valign_middle") { "middle" } else if has("valign_bottom") { "bottom" } else { "top" };
        let mut out = json!({ "align": align, "valign": valign });
        if cell["text"].is_object() {
            out["text"] = self.text(&cell["text"]);
        }
        if has("header") {
            out["is_header"] = true.into();
        }
        for name in ["colspan", "rowspan"] {
            if cell[name].as_i64().is_some_and(|n| n > 1) {
                out[name] = cell[name].clone();
            }
        }
        out
    }

    fn file(&self, block: &Value) -> Option<Value> {
        let find = |all: &Value, id: &Value| list(all).find(|m| m["id"] == *id).cloned();
        let mut out = if block["_"] == "pageBlockPhoto" {
            json!({ "type": "photo", "photo": file::photo(&find(self.photos, &block["photo_id"])?, self.place) })
        } else {
            let id = ["video_id", "audio_id", "document_id"].iter().map(|n| &block[*n]).find(|id| id.is_i64())?;
            let found = find(self.documents, id)?;
            let kind = if block["_"] == "pageBlockDocument" { "document" } else { file::kind_of(&found) };
            let (name, kind, ..) = FILES.iter().find(|f| f.1 == kind).unwrap_or(&FILES[5]);
            let mut out = json!({ "type": name });
            out[*name] = file::document(&found, kind, self.place)?;
            out
        };
        if block["spoiler"] == true {
            out["has_spoiler"] = true.into();
        }
        self.caption(&mut out, &block["caption"]);
        Some(out)
    }

    fn block(&self, block: &Value) -> Value {
        let name = block["_"].as_str().unwrap_or("");
        let text = |kind: &str| json!({ "type": kind, "text": self.text(&block["text"]) });
        let mut out = match name {
            "pageBlockParagraph" => return text("paragraph"),
            "pageBlockFooter" => return text("footer"),
            "pageBlockThinking" => return text("thinking"),
            "pageBlockDivider" => return json!({ "type": "divider" }),
            "pageBlockMath" => return json!({ "type": "mathematical_expression", "expression": block["source"] }),
            "pageBlockAnchor" => return json!({ "type": "anchor", "name": block["name"] }),
            "pageBlockPreformatted" => {
                let mut out = text("pre");
                if block["language"].as_str().is_some_and(|l| !l.is_empty()) {
                    out["language"] = block["language"].clone();
                }
                out
            }
            "pageBlockList" | "pageBlockOrderedList" => json!({ "type": "list", "items": self.items(block) }),
            "pageBlockBlockquote" | "pageBlockBlockquoteBlocks" => {
                let kind = if block["collapsed"] == true { "expandable_blockquote" } else { "blockquote" };
                let blocks = if block["blocks"].is_array() { self.blocks(&block["blocks"]) } else { json!([{ "type": "paragraph", "text": self.text(&block["text"]) }]) };
                let mut out = json!({ "type": kind, "blocks": blocks });
                self.put(&mut out, "credit", &block["caption"]);
                out
            }
            "pageBlockPullquote" => {
                let mut out = text("pullquote");
                self.put(&mut out, "credit", &block["caption"]);
                out
            }
            "pageBlockCollage" | "pageBlockSlideshow" => {
                let mut out = json!({ "type": if name == "pageBlockCollage" { "collage" } else { "slideshow" }, "blocks": self.blocks(&block["items"]) });
                self.caption(&mut out, &block["caption"]);
                out
            }
            "pageBlockTable" => {
                let row = |row: &Value| list(&row["cells"]).map(|c| self.cell(c)).collect::<Value>();
                let mut out = json!({ "type": "table", "cells": list(&block["rows"]).map(row).collect::<Value>() });
                for (name, there) in [("is_bordered", "bordered"), ("is_striped", "striped"), ("is_compact", "compact")] {
                    if block[there] == true {
                        out[name] = true.into();
                    }
                }
                self.put(&mut out, "caption", &block["title"]);
                out
            }
            "pageBlockDetails" => {
                let mut out = json!({ "type": "details", "summary": self.text(&block["title"]), "blocks": self.blocks(&block["blocks"]) });
                if block["open"] == true {
                    out["is_open"] = true.into();
                }
                out
            }
            "pageBlockMap" => {
                let place = json!({ "latitude": block["geo"]["lat"], "longitude": block["geo"]["long"] });
                let mut out = json!({ "type": "map", "location": place, "zoom": block["zoom"], "width": block["w"], "height": block["h"] });
                self.caption(&mut out, &block["caption"]);
                out
            }
            "pageBlockButtonRow" => {
                let mut out = json!({ "type": "buttons", "buttons": list(&block["buttons"]).map(|b| self.button(b)).collect::<Value>() });
                if let Some(align) = ["left", "center", "right"].iter().find(|a| block[format!("align_{a}")] == true) {
                    out["align"] = (*align).into();
                }
                out
            }
            _ => match name.strip_prefix("pageBlockHeading").and_then(|size| size.parse::<i64>().ok()) {
                Some(size) => {
                    let mut out = text("heading");
                    out["size"] = size.into();
                    out
                }
                None => return self.file(block).unwrap_or_else(|| json!({ "type": "unsupported" })),
            },
        };
        out.take()
    }
}

fn named<'a>(value: &'a Value, out: &mut HashSet<&'a str>) {
    match value {
        Value::Object(all) => {
            if value["_"] == "textAnchor" && value["text"]["_"] != "textEmpty" {
                out.extend(value["name"].as_str());
            }
            all.values().for_each(|v| named(v, out));
        }
        Value::Array(all) => all.iter().for_each(|v| named(v, out)),
        _ => {}
    }
}

fn plain(text: &Value) -> String {
    match text {
        Value::String(text) => text.clone(),
        Value::Array(all) => all.iter().map(plain).collect(),
        Value::Object(all) => match all.get("text") {
            Some(inside) => plain(inside),
            None => word(all.get("alternative_text").or(all.get("expression")).unwrap_or(&Value::Null)),
        },
        _ => String::new(),
    }
}

fn letters(mut n: i64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        out.push(b'a' + ((n - 1) % 26) as u8);
        n = (n - 1) / 26;
    }
    out.iter().rev().map(|b| *b as char).collect()
}

fn roman(mut n: i64) -> String {
    const PARTS: [(i64, &str); 13] =
        [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
    let mut out = String::new();
    for (value, letters) in PARTS {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}

fn label(n: i64, kind: &str) -> String {
    let text = match kind {
        "a" if n > 0 => letters(n),
        "A" if n > 0 => letters(n).to_uppercase(),
        "i" if (1..4000).contains(&n) => roman(n),
        "I" if (1..4000).contains(&n) => roman(n).to_uppercase(),
        _ => n.to_string(),
    };
    text + "."
}

pub fn shown(rich: &Value, place: Place, peers: &Peers) -> Value {
    let mut names = HashSet::new();
    named(&rich["blocks"], &mut names);
    let reader = Reader { photos: &rich["photos"], documents: &rich["documents"], place, peers, named: names };
    let mut out = json!({ "blocks": reader.blocks(&rich["blocks"]) });
    for (name, there) in [("is_rtl", "rtl"), ("is_partial", "part")] {
        if rich[there] == true {
            out[name] = true.into();
        }
    }
    out
}

pub fn quoted(texts: &Value, peers: &Peers) -> Value {
    let reader = Reader { photos: &Value::Null, documents: &Value::Null, place: Place::default(), peers, named: HashSet::new() };
    list(texts).map(|t| reader.text(t)).collect()
}
