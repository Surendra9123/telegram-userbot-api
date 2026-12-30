// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod html;
pub mod markdown;

use crate::accounts::peers::Peers;
use crate::schema::encode::number;
use crate::text::markdown::INSIDE_OUT;
use crate::utils::utf16_len;
use serde_json::{json, Map, Value};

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

const DATE_FLAGS: [(char, &str); 5] = [('w', "day_of_week"), ('d', "short_date"), ('D', "long_date"), ('t', "short_time"), ('T', "long_time")];
const FOUND_BY_TELEGRAM: usize = 9;

#[derive(Clone, PartialEq, Debug)]
pub struct Span {
    pub kind: String,
    pub at: i64,
    pub size: i64,
    pub arg: String,
}

pub type Parsed = Result<(String, Vec<Span>), String>;

pub struct Text<'a> {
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

pub fn units(first: u8) -> i64 {
    match first {
        0x80..=0xbf => 0,
        0xf0.. => 2,
        _ => 1,
    }
}

fn rank(kind: &str) -> usize {
    INSIDE_OUT.iter().position(|k| *k == kind).unwrap_or(INSIDE_OUT.len())
}

pub fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0 | 0x0b)
}

pub fn parameters(query: &str) -> impl Iterator<Item = (&str, &str)> {
    query.split('#').next().unwrap_or("").split('&').map(|p| p.split_once('=').unwrap_or((p, "")))
}

pub fn tg_query<'a>(url: &'a str, host: &str) -> Option<&'a str> {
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

pub fn link(url: &str) -> Option<(&'static str, String)> {
    mentioned(url).map(|id| ("text_mention", id)).or_else(|| checked_link(url).map(|url| ("text_link", url)))
}

pub fn emoji_id(id: &str) -> bool {
    id.parse::<i64>().is_ok_and(|n| n != 0 && n.to_string() == id)
}

pub fn date(unix: &str, format: &str) -> Result<String, String> {
    let good = format.eq_ignore_ascii_case("r") || format.chars().all(|c| c == 'W' || DATE_FLAGS.iter().any(|(f, _)| *f == c));
    if !good {
        return Err("Invalid date format used".into());
    }
    let unix = unix.parse::<i32>().ok().filter(|n| *n > 0).ok_or("Invalid Unix time specified")?;
    Ok(format!("{unix} {format}"))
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

pub fn date_parts(unix: &str, format: &str) -> Result<Value, String> {
    date(unix, format).map(|text| date_flags(&text))
}

fn date_flags(text: &str) -> Value {
    let (unix, format) = text.split_once(' ').unwrap_or((text, ""));
    let mut out = json!({ "date": unix });
    if format.eq_ignore_ascii_case("r") {
        out["relative"] = true.into();
    } else {
        DATE_FLAGS.iter().filter(|(c, _)| format.contains(*c) || *c == 'w' && format.contains('W')).for_each(|(_, name)| out[*name] = true.into());
    }
    out
}

pub fn date_format(about: &Value) -> String {
    if about["relative"] == true { "r".into() } else { DATE_FLAGS.iter().filter(|(_, n)| about[*n] == true).map(|(c, _)| *c).collect() }
}

pub fn given(entities: &Value) -> Vec<Span> {
    let one = |e: &Value| {
        let kind = e["type"].as_str()?;
        let word = |name: &str| e[name].as_str().map(str::to_string).or_else(|| number(&e[name]).map(|n| n.to_string())).unwrap_or_default();
        let arg = match kind {
            "text_link" if e["is_exact"] == true => word("url"),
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
                let id = s.arg.parse::<i64>().ok().filter(|id| *id > 0 && peers.is_open(*id))?;
                ("inputMessageEntityMentionName", json!({ "user_id": id }))
            }
            "custom_emoji" => ("messageEntityCustomEmoji", json!({ "document_id": s.arg })),
            "blockquote" => ("messageEntityBlockquote", json!({})),
            "expandable_blockquote" => ("messageEntityBlockquote", json!({ "collapsed": true })),
            "date_time" => ("messageEntityFormattedDate", date_flags(&s.arg)),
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
                put("date_time_format", date_format(e).into());
                "date_time"
            }
            _ => SAME.iter().find(|(_, n)| *n == name)?.0,
        };
        put("type", kind.into());
        Some(Value::Object(out))
    };
    entities.as_array().into_iter().flatten().filter_map(one).collect()
}
