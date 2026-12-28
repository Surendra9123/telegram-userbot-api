// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::Peers;
use crate::schema::encode::number;
use crate::util::utf16_len;
use serde_json::{json, Map, Value};

#[derive(Clone, PartialEq, Debug)]
pub struct Span {
    pub kind: String,
    pub at: i64,
    pub size: i64,
    pub arg: String,
}

pub type Parsed = Result<(String, Vec<Span>), String>;

const SAME: [(&str, &str); 15] = [
    ("mention", "messageEntityMention"),
    ("hashtag", "messageEntityHashtag"),
    ("cashtag", "messageEntityCashtag"),
    ("bot_command", "messageEntityBotCommand"),
    ("url", "messageEntityUrl"),
    ("email", "messageEntityEmail"),
    ("phone_number", "messageEntityPhone"),
    ("bank_card_number", "messageEntityBankCard"),
    ("ton_address", "messageEntityTonAddress"),
    ("bold", "messageEntityBold"),
    ("italic", "messageEntityItalic"),
    ("underline", "messageEntityUnderline"),
    ("strikethrough", "messageEntityStrike"),
    ("spoiler", "messageEntitySpoiler"),
    ("code", "messageEntityCode"),
];
const INSIDE_OUT: [&str; 12] = [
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
const FOUND_BY_TELEGRAM: usize = 9;
const DATE_FLAGS: [(char, &str); 5] = [('t', "short_time"), ('T', "long_time"), ('d', "short_date"), ('D', "long_date"), ('w', "day_of_week")];

fn units(first: u8) -> i64 {
    match first {
        0x80..=0xbf => 0,
        0xf0.. => 2,
        _ => 1,
    }
}

struct Text<'a> {
    from: &'a [u8],
    i: usize,
    out: Vec<u8>,
    units: i64,
    broken: bool,
}

impl<'a> Text<'a> {
    fn new(text: &'a str) -> Self {
        Text { from: text.as_bytes(), i: 0, out: Vec::with_capacity(text.len()), units: 0, broken: false }
    }

    fn at(&self, ahead: usize) -> u8 {
        self.from.get(self.i + ahead).copied().unwrap_or(0)
    }

    fn ended(&self) -> bool {
        self.i >= self.from.len()
    }

    fn keep(&mut self) {
        let byte = self.at(0);
        self.units += units(byte);
        self.out.push(byte);
        self.i += 1;
    }

    fn put(&mut self, c: char) {
        self.units += c.len_utf16() as i64;
        self.out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
    }

    fn slice(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.from[from.min(self.i)..self.i]).into_owned()
    }

    fn skip_while(&mut self, test: impl Fn(u8) -> bool) {
        while !self.ended() && test(self.at(0)) {
            self.i += 1;
        }
    }

    fn skip_line_end(&mut self) {
        let (a, b) = (self.at(0), self.at(1));
        if a == b'\n' || a == b'\r' {
            self.i += if (b == b'\n' || b == b'\r') && a != b { 2 } else { 1 };
        }
    }

    fn language(&mut self) -> String {
        let from = self.i;
        self.skip_while(|c| !space(c) && c != b'`');
        let found = if self.ended() || self.at(0) == b'`' { String::new() } else { self.slice(from) };
        if found.is_empty() {
            self.i = from;
        }
        self.skip_line_end();
        found
    }

    fn done(self, mut spans: Vec<Span>) -> Parsed {
        spans.sort_by(|a, b| a.at.cmp(&b.at).then(b.size.cmp(&a.size)).then(rank(&a.kind).cmp(&rank(&b.kind))));
        match String::from_utf8(self.out) {
            Ok(text) if !self.broken => Ok((text, spans)),
            _ => Err("Text contains invalid Unicode characters after decoding HTML entities, check for unmatched surrogate code units".into()),
        }
    }
}

fn rank(kind: &str) -> usize {
    INSIDE_OUT.iter().position(|k| *k == kind).unwrap_or(INSIDE_OUT.len())
}

fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0b)
}

fn parameters(query: &str) -> impl Iterator<Item = (&str, &str)> {
    query.split('#').next().unwrap_or("").split('&').map(|p| p.split_once('=').unwrap_or((p, "")))
}

fn tg_query<'a>(url: &'a str, host: &str) -> Option<&'a str> {
    let rest = url.get(3..).filter(|_| url[..3].eq_ignore_ascii_case("tg:"))?;
    let rest = rest.strip_prefix("//").unwrap_or(rest);
    let rest = rest.get(host.len()..).filter(|_| rest[..host.len()].eq_ignore_ascii_case(host))?;
    rest.strip_prefix('/').unwrap_or(rest).strip_prefix('?')
}

fn mentioned(url: &str) -> Option<String> {
    parameters(tg_query(url, "user")?).find(|(k, _)| k.eq_ignore_ascii_case("id")).map(|(_, v)| v.to_string()).filter(|v| v.parse::<i64>().is_ok_and(|n| n > 0))
}

fn checked_link(url: &str) -> Option<String> {
    let lower = url.to_ascii_lowercase();
    for scheme in ["tg:", "ton:", "tonsite:"] {
        if lower.starts_with(scheme) {
            let rest = &url[scheme.len()..];
            let rest = rest.strip_prefix("//").unwrap_or(rest);
            let host = rest.find(['/', '?', '#']).map_or(rest, |i| &rest[..i]);
            let good = !host.is_empty() && host.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'.' && scheme == "tonsite:");
            return good.then(|| format!("{scheme}//{rest}"));
        }
    }
    let (scheme, rest) = match () {
        _ if lower.starts_with("https://") => ("https://", &url[8..]),
        _ if lower.starts_with("http://") => ("http://", &url[7..]),
        _ => ("http://", url),
    };
    let (host, path) = rest.find(['/', '?', '#']).map_or((rest, ""), |i| rest.split_at(i));
    let name = host.rsplit('@').next().unwrap_or(host);
    let odd = |c: char| c.is_whitespace() || c.is_ascii_control() || "\"'<>\\^`{|}".contains(c);
    if name.contains("://") || host.contains(odd) || !(name.contains('.') || name.starts_with('[')) || name.split(':').next().is_some_and(str::is_empty) {
        return None;
    }
    let path = path.chars().map(|c| if c == ' ' { "%20".to_string() } else { c.to_string() }).collect::<String>();
    Some(format!("{scheme}{}{}{path}", host.to_lowercase(), if path.starts_with('/') { "" } else { "/" }))
}

fn link(url: &str) -> Option<(&'static str, String)> {
    mentioned(url).map(|id| ("text_mention", id)).or_else(|| checked_link(url).map(|url| ("text_link", url)))
}

fn emoji_id(id: &str) -> bool {
    id.parse::<i64>().is_ok_and(|n| n != 0 && n.to_string() == id)
}

fn date(unix: &str, format: &str) -> Result<String, String> {
    let good = format.eq_ignore_ascii_case("r") || format.chars().all(|c| c == 'W' || DATE_FLAGS.iter().any(|(f, _)| *f == c));
    if !good {
        return Err("Invalid date format used".into());
    }
    let unix = unix.parse::<i32>().ok().filter(|n| *n > 0).ok_or("Invalid Unix time specified")?;
    Ok(format!("{unix} {format}"))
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

struct Open {
    kind: &'static str,
    arg: String,
    at: i64,
    begin: usize,
    out: usize,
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

struct Tag {
    name: String,
    arg: String,
    unix: String,
    at: i64,
    out: usize,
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

fn without_returns(text: String, spans: &mut [Span]) -> String {
    let mut gone = Vec::new();
    let mut at = 0;
    for c in text.chars() {
        if c == '\r' {
            gone.push(at);
        }
        at += c.len_utf16() as i64;
    }
    if gone.is_empty() {
        return text;
    }
    let before = |at: i64| at - gone.partition_point(|g| *g < at) as i64;
    for s in spans {
        let end = before(s.at + s.size);
        s.at = before(s.at);
        s.size = end - s.at;
    }
    text.replace('\r', "")
}

pub fn trim((text, mut spans): (String, Vec<Span>)) -> (String, Vec<Span>) {
    let text = without_returns(text, &mut spans);
    let kept = text.trim_end().len();
    let whole = utf16_len(&text[..kept]) as i64;
    spans.retain_mut(|s| {
        s.size = s.size.min(whole - s.at);
        s.size > 0 && s.at >= 0
    });
    let first = spans.iter().map(|s| s.at).min().unwrap_or(whole);
    let lead = text[..kept].bytes().take_while(|c| *c == b' ' || *c == b'\n').count().min(first as usize);
    spans.iter_mut().for_each(|s| s.at -= lead as i64);
    (text[lead..kept].to_string(), spans)
}

pub fn given(entities: &Value) -> Vec<Span> {
    let one = |e: &Value| {
        let kind = e["type"].as_str()?;
        let word = |name: &str| e[name].as_str().map(str::to_string).or_else(|| number(&e[name]).map(|n| n.to_string())).unwrap_or_default();
        let arg = match kind {
            "text_link" => checked_link(&word("url"))?,
            "text_mention" => number(&e["user"]["id"])?.to_string(),
            "pre" => word("language"),
            "custom_emoji" => word("custom_emoji_id"),
            "date_time" => date(&word("unix_time"), &word("date_time_format")).ok()?,
            _ => String::new(),
        };
        Some(Span { kind: kind.into(), at: number(&e["offset"])?, size: number(&e["length"])?, arg })
    };
    entities.as_array().into_iter().flatten().filter_map(one).collect()
}

pub fn to_telegram(spans: &[Span], peers: &Peers) -> Value {
    let one = |s: &Span| {
        let (name, more) = match s.kind.as_str() {
            "pre" => ("messageEntityPre", json!({ "language": s.arg })),
            "text_link" => ("messageEntityTextUrl", json!({ "url": s.arg })),
            "text_mention" => {
                let id = s.arg.parse::<i64>().ok().filter(|id| *id == peers.me || peers.hash(*id).is_some())?;
                ("inputMessageEntityMentionName", json!({ "user_id": id }))
            }
            "custom_emoji" => ("messageEntityCustomEmoji", json!({ "document_id": s.arg })),
            "blockquote" => ("messageEntityBlockquote", json!({})),
            "expandable_blockquote" => ("messageEntityBlockquote", json!({ "collapsed": true })),
            "date_time" => {
                let (unix, format) = s.arg.split_once(' ')?;
                let mut more = json!({ "date": unix });
                if format.eq_ignore_ascii_case("r") {
                    more["relative"] = true.into();
                } else {
                    DATE_FLAGS.iter().filter(|(c, _)| format.contains(*c) || *c == 'w' && format.contains('W')).for_each(|(_, name)| more[*name] = true.into());
                }
                ("messageEntityFormattedDate", more)
            }
            kind => (SAME[FOUND_BY_TELEGRAM..].iter().find(|(k, _)| *k == kind)?.1, json!({})),
        };
        let mut out = more;
        out["_"] = name.into();
        out["offset"] = s.at.into();
        out["length"] = s.size.into();
        Some(out)
    };
    spans.iter().filter_map(one).collect()
}

pub fn from_telegram(entities: &Value, peers: &Peers) -> Value {
    let one = |e: &Value| {
        let name = e["_"].as_str()?;
        let mut out = Map::new();
        out.insert("offset".into(), e["offset"].clone());
        out.insert("length".into(), e["length"].clone());
        let mut put = |name: &str, value: Value| out.insert(name.into(), value);
        let kind = match name {
            "messageEntityPre" => {
                if e["language"].as_str().is_some_and(|l| !l.is_empty()) {
                    put("language", e["language"].clone());
                }
                "pre"
            }
            "messageEntityTextUrl" => {
                put("url", e["url"].clone());
                "text_link"
            }
            "messageEntityMentionName" => {
                put("user", peers.user(e["user_id"].as_i64()?));
                "text_mention"
            }
            "messageEntityCustomEmoji" => {
                put("custom_emoji_id", e["document_id"].to_string().into());
                "custom_emoji"
            }
            "messageEntityBlockquote" if e["collapsed"] == true => "expandable_blockquote",
            "messageEntityBlockquote" => "blockquote",
            "messageEntityFormattedDate" => {
                put("unix_time", e["date"].clone());
                let format = if e["relative"] == true { "r".into() } else { DATE_FLAGS.iter().filter(|(_, n)| e[*n] == true).map(|(c, _)| *c).collect::<String>() };
                put("date_time_format", format.into());
                "date_time"
            }
            _ => SAME.iter().find(|(_, n)| *n == name)?.0,
        };
        put("type", kind.into());
        Some(Value::Object(out))
    };
    entities.as_array().into_iter().flatten().filter_map(one).collect()
}
