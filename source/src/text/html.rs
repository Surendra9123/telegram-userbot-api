// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{date, emoji_id, link, space, Parsed, Span, Text};

struct Tag {
    name: String,
    arg: String,
    unix: String,
    at: i64,
    out: usize,
}

fn html_letter(t: &mut Text) -> Option<char> {
    let rest = &t.from[t.i + 1..];
    let run = |from: usize, test: fn(&u8) -> bool| rest[from.min(rest.len())..].iter().take_while(|c| test(c)).count();
    let word = |from: usize, to: usize| std::str::from_utf8(&rest[from..to]).unwrap_or("");
    let (found, end) = if rest.first() == Some(&b'#') {
        let hex = matches!(rest.get(1), Some(b'x' | b'X'));
        let from = if hex { 2 } else { 1 };
        let end = from + run(from, if hex { |c| c.is_ascii_hexdigit() } else { |c| c.is_ascii_digit() });
        let code = u32::from_str_radix(word(from, end), if hex { 16 } else { 10 }).ok()?;
        if code == 0 || code >= 0x10ffff || end + 1 >= 10 {
            return None;
        }
        t.broken |= char::from_u32(code).is_none();
        (char::from_u32(code).unwrap_or(' '), end)
    } else {
        let end = run(0, |c| c.is_ascii_alphabetic());
        let found = match word(0, end) {
            "lt" => '<',
            "gt" => '>',
            "amp" => '&',
            "quot" => '"',
            _ => return None,
        };
        (found, end)
    };
    t.i += 1 + end + (rest.get(end) == Some(&b';')) as usize;
    Some(found)
}

fn html_value(t: &mut Text) -> Result<String, String> {
    let quote = t.at(0);
    if quote != b'\'' && quote != b'"' {
        let from = t.i;
        t.skip_while(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-');
        if !t.ended() && !space(t.at(0)) && t.at(0) != b'>' {
            return Err(format!("Unexpected end of name token at byte offset {from}"));
        }
        return Ok(t.slice(from).to_lowercase());
    }
    t.i += 1;
    let mut out = Vec::new();
    while !t.ended() && t.at(0) != quote {
        match if t.at(0) == b'&' { html_letter(t) } else { None } {
            Some(c) => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
            None => {
                out.push(t.at(0));
                t.i += 1;
            }
        }
    }
    t.i += 1;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

fn html_tag(t: &mut Text) -> Result<Tag, String> {
    const KNOWN: [&str; 17] =
        ["a", "b", "strong", "i", "em", "s", "strike", "del", "u", "ins", "tg-spoiler", "tg-emoji", "tg-time", "span", "pre", "code", "blockquote"];
    let begin = t.i;
    t.i += 1;
    t.skip_while(|c| !space(c) && c != b'>');
    if t.ended() {
        return Err(format!("Unclosed start tag at byte offset {begin}"));
    }
    let name = t.slice(begin + 1).to_lowercase();
    if !KNOWN.contains(&name.as_str()) {
        return Err(format!("Unsupported start tag \"{name}\" at byte offset {begin}"));
    }
    let mut tag = Tag { name, arg: String::new(), unix: String::new(), at: t.units, out: t.out.len() };
    let unclosed = |tag: &Tag| format!("Unclosed start tag \"{}\" at byte offset {begin}", tag.name);
    loop {
        t.skip_while(space);
        if t.ended() {
            return Err(unclosed(&tag));
        }
        if t.at(0) == b'>' {
            break;
        }
        let from = t.i;
        t.skip_while(|c| !space(c) && !b"=>/\"'".contains(&c));
        let attribute = t.slice(from);
        if attribute.is_empty() {
            return Err(format!("Empty attribute name in the tag \"{}\" at byte offset {begin}", tag.name));
        }
        t.skip_while(space);
        let mut value = String::new();
        if t.at(0) == b'=' {
            t.i += 1;
            t.skip_while(space);
            if t.ended() {
                return Err(unclosed(&tag));
            }
            value = html_value(t)?;
            if t.ended() {
                return Err(format!("Unclosed start tag at byte offset {begin}"));
            }
        } else if t.ended() {
            return Err(unclosed(&tag));
        }
        match (tag.name.as_str(), attribute.as_str()) {
            ("a", "href") | ("tg-emoji", "emoji-id") | ("tg-time", "format") => tag.arg = value,
            ("code", "class") => tag.arg = value.strip_prefix("language-").map_or(std::mem::take(&mut tag.arg), str::to_string),
            ("span", "class") => tag.arg = value.strip_prefix("tg-").map_or(std::mem::take(&mut tag.arg), str::to_string),
            ("blockquote", "expandable") => tag.arg = "1".into(),
            ("tg-time", "unix") => tag.unix = value,
            _ => {}
        }
    }
    t.i += 1;
    if tag.name == "span" && tag.arg != "spoiler" {
        return Err(format!("Tag \"span\" must have class \"tg-spoiler\" at byte offset {begin}"));
    }
    Ok(tag)
}

fn html_span(t: &Text, tag: Tag, spans: &mut Vec<Span>) -> Result<(), String> {
    let (at, size) = (tag.at, t.units - tag.at);
    let twin = |s: &&mut Span, kind: &str| s.kind == kind && s.at == at && s.size == size;
    let (kind, arg) = match tag.name.as_str() {
        "i" | "em" => ("italic", String::new()),
        "b" | "strong" => ("bold", String::new()),
        "s" | "strike" | "del" => ("strikethrough", String::new()),
        "u" | "ins" => ("underline", String::new()),
        "tg-spoiler" | "span" => ("spoiler", String::new()),
        "tg-emoji" => match tag.arg {
            id if emoji_id(&id) => ("custom_emoji", id),
            _ => return Err("Invalid custom emoji identifier specified".into()),
        },
        "tg-time" => ("date_time", date(&tag.unix, &tag.arg)?),
        "a" => {
            let url = if tag.arg.is_empty() { String::from_utf8_lossy(&t.out[tag.out..]).into_owned() } else { tag.arg };
            match link(&url) {
                Some(found) => found,
                None => return Ok(()),
            }
        }
        "pre" => {
            if let Some(code) = spans.last_mut().filter(|s| twin(s, "code") && !s.arg.is_empty()) {
                code.kind = "pre".into();
                return Ok(());
            }
            ("pre", String::new())
        }
        "code" => {
            if let Some(pre) = spans.last_mut().filter(|s| twin(s, "pre") && !tag.arg.is_empty()) {
                pre.arg = tag.arg;
                return Ok(());
            }
            ("code", tag.arg)
        }
        _ if tag.arg.is_empty() => ("blockquote", String::new()),
        _ => ("expandable_blockquote", String::new()),
    };
    spans.push(Span { kind: kind.into(), at, size, arg });
    Ok(())
}

pub fn html(text: &str) -> Parsed {
    let mut t = Text::new(text);
    let mut spans = Vec::new();
    let mut open: Vec<Tag> = Vec::new();
    while !t.ended() {
        if t.at(0) == b'&' {
            if let Some(c) = html_letter(&mut t) {
                t.put(c);
                continue;
            }
        }
        if t.at(0) != b'<' {
            t.keep();
            continue;
        }
        if t.at(1) != b'/' {
            open.push(html_tag(&mut t)?);
            continue;
        }
        let begin = t.i;
        let Some(tag) = open.pop() else { return Err(format!("Unexpected end tag at byte offset {begin}")) };
        t.i += 2;
        t.skip_while(|c| !space(c) && c != b'>');
        let name = t.slice(begin + 2).to_lowercase();
        t.skip_while(space);
        if t.at(0) != b'>' {
            return Err(format!("Unclosed end tag at byte offset {begin}"));
        }
        t.i += 1;
        if !name.is_empty() && name != tag.name {
            return Err(format!("Unmatched end tag at byte offset {begin}, expected \"</{}>\", found \"</{name}>\"", tag.name));
        }
        if t.units > tag.at {
            html_span(&t, tag, &mut spans)?;
        }
    }
    if let Some(left) = open.last() {
        return Err(format!("Can't find end tag corresponding to start tag \"{}\"", left.name));
    }
    spans.iter_mut().filter(|s| s.kind == "code").for_each(|s| s.arg.clear());
    t.done(spans)
}
