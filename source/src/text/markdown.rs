// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{date, emoji_id, link, parameters, tg_query, units, Parsed, Span, Text};

pub const INSIDE_OUT: [&str; 12] = [
    "blockquote",
    "expandable_blockquote",
    "pre",
    "code",
    "date_time",
    "text_link",
    "text_mention",
    "bold",
    "italic",
    "underline",
    "strikethrough",
    "spoiler",
];

struct Open {
    kind: &'static str,
    arg: String,
    at: i64,
    begin: usize,
    out: usize,
}

pub fn markdown(text: &str) -> Parsed {
    let mut t = Text::new(text);
    let mut spans = Vec::new();
    while !t.ended() {
        let c = t.at(0);
        if c == b'\\' && matches!(t.at(1), b'_' | b'*' | b'`' | b'[') {
            t.i += 1;
            t.keep();
            continue;
        }
        if !matches!(c, b'_' | b'*' | b'`' | b'[') {
            t.keep();
            continue;
        }
        let begin = t.i;
        let end = if c == b'[' { b']' } else { c };
        let block = c == b'`' && t.at(1) == b'`' && t.at(2) == b'`';
        t.i += if block { 3 } else { 1 };
        let mut arg = if block { t.language() } else { String::new() };
        let (at, inside) = (t.units, t.i);
        while !t.ended() && (t.at(0) != end || block && !(t.at(1) == b'`' && t.at(2) == b'`')) {
            t.keep();
        }
        if t.ended() {
            return Err(format!("Can't find end of the entity starting at byte offset {begin}"));
        }
        let mut kind = match c {
            b'_' => "italic",
            b'*' => "bold",
            _ if block => "pre",
            _ => "code",
        };
        if c == b'[' {
            let mut url = t.slice(inside);
            if t.at(1) == b'(' {
                t.i += 2;
                let from = t.i;
                t.skip_while(|c| c != b')');
                url = t.slice(from);
            }
            match link(&url) {
                Some(found) => (kind, arg) = found,
                None => kind = "",
            }
        }
        if t.units > at && !kind.is_empty() {
            spans.push(Span { kind: kind.into(), at, size: t.units - at, arg });
        }
        t.i += if block { 3 } else { 1 };
    }
    t.done(spans)
}

fn escaped(t: &Text) -> bool {
    t.at(0) == b'\\' && (1..=126).contains(&t.at(1))
}

fn bracket_url(t: &mut Text) -> Result<String, String> {
    t.i += 2;
    let begin = t.i;
    let mut url = Vec::new();
    while !t.ended() && t.at(0) != b')' {
        t.i += escaped(t) as usize;
        url.push(t.at(0));
        t.i += 1;
    }
    if t.at(0) != b')' {
        return Err(format!("Can't find end of a URL at byte offset {begin}"));
    }
    Ok(String::from_utf8_lossy(&url).into_owned())
}

fn no_end(open: &Open) -> String {
    let name = match open.kind {
        "text_link" => "TextUrl",
        "pre" if !open.arg.is_empty() => "PreCode",
        "custom_emoji" => "CustomEmoji",
        "blockquote" => "BlockQuote",
        "bold" => "Bold",
        "italic" => "Italic",
        "underline" => "Underline",
        "strikethrough" => "Strikethrough",
        "spoiler" => "Spoiler",
        "code" => "Code",
        _ => "Pre",
    };
    format!("Can't find end of {name} entity at byte offset {}", open.begin)
}

pub fn markdown_v2(text: &str) -> Parsed {
    let mut t = Text::new(text);
    let mut spans = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let (mut quoted, mut line_start) = (false, true);
    while !t.ended() {
        let c = t.at(0);
        if escaped(&t) {
            t.i += 1;
            if t.at(0) != b'\r' {
                line_start = t.at(0) == b'\n';
            }
            t.keep();
            continue;
        }
        let top = open.last().map_or("", |o| o.kind);
        let reserved = if top == "code" || top == "pre" { c == b'`' } else { b"_*[]()~`>#+-=|{}.!\n".contains(&c) };
        if !reserved {
            line_start &= c == b'\r' || units(c) == 0;
            t.keep();
            continue;
        }
        let quote_ends = quoted && c == b'\n' && t.at(1) != b'>';
        let ends = !open.is_empty()
            && (quote_ends
                || match top {
                    "bold" => c == b'*',
                    "italic" => c == b'_' && t.at(1) != b'_',
                    "underline" => c == b'_' && t.at(1) == b'_',
                    "strikethrough" => c == b'~',
                    "spoiler" => c == b'|' && t.at(1) == b'|',
                    "code" => c == b'`',
                    "pre" => c == b'`' && t.at(1) == b'`' && t.at(2) == b'`',
                    "text_link" | "custom_emoji" => c == b']',
                    _ => false,
                });
        if !ends {
            let begin = t.i;
            let mut arg = String::new();
            let mut skip = 1;
            let kind = match c {
                b'_' if t.at(1) == b'_' => {
                    skip = 2;
                    "underline"
                }
                b'_' => "italic",
                b'*' => "bold",
                b'~' => "strikethrough",
                b'|' if t.at(1) == b'|' => {
                    skip = 2;
                    "spoiler"
                }
                b'[' => "text_link",
                b'!' if t.at(1) == b'[' => {
                    skip = 2;
                    "custom_emoji"
                }
                b'`' if t.at(1) == b'`' && t.at(2) == b'`' => {
                    t.i += 3;
                    skip = 0;
                    arg = t.language();
                    "pre"
                }
                b'`' => "code",
                b'\n' => {
                    t.keep();
                    line_start = true;
                    continue;
                }
                b'>' if line_start && quoted => {
                    t.i += 1;
                    continue;
                }
                b'>' if line_start => {
                    quoted = true;
                    "blockquote"
                }
                _ => return Err(format!("Character '{}' is reserved and must be escaped with the preceding '\\'", c as char)),
            };
            t.i += skip;
            open.push(Open { kind, arg, at: t.units, begin, out: t.out.len() });
            continue;
        }
        let Some(mut last) = open.pop() else { continue };
        let mut kind = last.kind;
        if c == b'\n' && kind != "blockquote" {
            let hidden = last.begin + 2 == t.i || last.begin + 3 == t.i && t.out.last() == Some(&b'\r');
            if kind != "spoiler" || !hidden {
                return Err(no_end(&last));
            }
            let Some(next) = open.pop() else { continue };
            if next.kind != "blockquote" {
                return Err(no_end(&next));
            }
            (last, kind) = (next, "expandable_blockquote");
        }
        let mut wanted = t.units > last.at;
        let mut skip = 1;
        match kind {
            "underline" | "spoiler" => skip = 2,
            "pre" => skip = 3,
            "text_link" => {
                let url = if t.at(1) == b'(' { bracket_url(&mut t)? } else { String::from_utf8_lossy(&t.out[last.out..]).into_owned() };
                match link(&url) {
                    Some(found) => (kind, last.arg) = found,
                    None => wanted = false,
                }
            }
            "custom_emoji" => {
                if t.at(1) != b'(' {
                    return Err("The entity must contain a tg://emoji or tg://time URL".into());
                }
                let url = bracket_url(&mut t)?;
                let get = |query: &str, name: &str| parameters(query).find(|(k, _)| *k == name).map(|(_, v)| v.to_string()).unwrap_or_default();
                let emoji = tg_query(&url, "emoji").map(|q| get(q, "id")).filter(|id| emoji_id(id));
                let time = tg_query(&url, "time").and_then(|q| date(&get(q, "unix"), &get(q, "format")).ok());
                (kind, last.arg) = match (emoji, time) {
                    (Some(id), _) => ("custom_emoji", id),
                    (_, Some(time)) => ("date_time", time),
                    _ => return Err("Invalid tg://emoji or tg://time URL specified".into()),
                };
            }
            "blockquote" | "expandable_blockquote" => {
                quoted = false;
                line_start = true;
                skip = 0;
                t.keep();
                wanted = true;
            }
            _ => {}
        }
        t.i += skip;
        if wanted {
            spans.push(Span { kind: kind.into(), at: last.at, size: t.units - last.at, arg: last.arg });
        }
    }
    if quoted {
        let mut kind = "blockquote";
        if open.last().is_some_and(|o| o.kind == "spoiler" && o.begin + 2 == text.len()) {
            open.pop();
            kind = "expandable_blockquote";
        }
        if let Some(last) = open.pop_if(|o| o.kind == "blockquote").filter(|o| t.units > o.at) {
            spans.push(Span { kind: kind.into(), at: last.at, size: t.units - last.at, arg: String::new() });
        }
    }
    match open.last() {
        Some(left) => Err(no_end(left)),
        None => t.done(spans),
    }
}
