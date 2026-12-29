// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::framing::Secret;
use crate::schema::encode::from_base64;
use crate::server::http::unescaped;
use form_urlencoded::byte_serialize;
use serde_json::{json, Value};
use std::rc::Rc;

pub const DIRECT: &str = "direct";
const PLAIN: usize = 16;
const PADDED: u8 = 0xdd;
const DISGUISED: u8 = 0xee;
const WITH_PATH: u8 = 0x70;
const LONGEST_DOMAIN: usize = 182;
const LONGEST_NAME: usize = 255;
const LONGEST_PATH: usize = 128;
const HTTPS: u16 = 443;
const SOCKS: u16 = 1080;
const FORMS: &str = "write a proxy as socks5://user:password@host:port, socks4://, http://, https://, mtproxy://secret@host:port, web://secret@host/path, a tg:// or t.me link, or direct";
const SITES: [&str; 6] = ["t.me", "t.org", "t.dog", "telegram.me", "telegram.org", "telegram.dog"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Socks4,
    Socks5,
    Http,
    Https,
    MtProxy,
    Web,
}

const KINDS: [(&str, Kind, u16); 8] = [
    ("socks4", Kind::Socks4, SOCKS),
    ("socks5", Kind::Socks5, SOCKS),
    ("http", Kind::Http, 0),
    ("https", Kind::Https, HTTPS),
    ("mtproxy", Kind::MtProxy, HTTPS),
    ("web", Kind::Web, HTTPS),
    ("socks4a", Kind::Socks4, SOCKS),
    ("socks5h", Kind::Socks5, SOCKS),
];

#[derive(Clone, PartialEq)]
pub struct Proxy {
    pub kind: Kind,
    pub host: String,
    pub port: u16,
    pub login: Option<(String, String)>,
    pub secret: Option<Secret>,
    pub domain: Option<String>,
    pub path: String,
}

pub type Entry = Option<Rc<Proxy>>;

#[derive(Default)]
struct Parts {
    host: String,
    port: Option<String>,
    path: String,
    user: String,
    password: String,
    secret: String,
}

fn bytes_of(text: &str) -> Option<Vec<u8>> {
    let hex = |at: usize| text.get(at..at + 2).and_then(|two| u8::from_str_radix(two, 16).ok());
    if text.len() % 2 == 0 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return (0..text.len()).step_by(2).map(hex).collect();
    }
    from_base64(text)
}

fn read_secret(text: &str) -> Result<(Secret, Option<String>), String> {
    let data = bytes_of(text.trim()).ok_or("the secret of the proxy must be hex or base64")?;
    let key = |from: usize| Secret { key: std::array::from_fn(|i| data[from + i]), padded: from > 0 };
    match (data.len(), data.first()) {
        (PLAIN, _) => Ok((key(0), None)),
        (17, Some(&PADDED)) => Ok((key(1), None)),
        (18.., Some(&DISGUISED)) => {
            let domain = String::from_utf8(data[17..].to_vec()).ok().filter(|d| d.len() <= LONGEST_DOMAIN && d.bytes().all(|b| b.is_ascii_graphic()));
            Ok((key(1), Some(domain.ok_or("the secret of the proxy names a wrong domain")?)))
        }
        _ => Err("the secret of the proxy has a wrong length".into()),
    }
}

fn web_secret(text: &str) -> String {
    match bytes_of(text.trim()) {
        Some(data) if data.len() > PLAIN && data[0] == WITH_PATH => hex(&data[1..]),
        _ => text.to_string(),
    }
}

fn web_place(text: &str) -> (String, String) {
    let text = text.trim();
    let text = text.get(..8).filter(|s| s.eq_ignore_ascii_case("https://")).map_or(text, |_| &text[8..]);
    let (host, path) = text.split_once('/').unwrap_or((text, ""));
    (host.to_string(), path.to_string())
}

fn is_path(path: &str) -> bool {
    let good = |part: &str| part.bytes().enumerate().all(|(i, b)| b.is_ascii_alphanumeric() || i > 0 && b"-_".contains(&b));
    path.len() <= LONGEST_PATH && (path.is_empty() || path.split('/').all(|p| !p.is_empty() && good(p)))
}

fn is_site(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    let good = |l: &&str| (1..64).contains(&l.len()) && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let last = labels.last().copied().unwrap_or("");
    let is_number = last.strip_prefix("0x").map_or_else(|| last.bytes().all(|b| b.is_ascii_digit()), |n| n.bytes().all(|b| b.is_ascii_hexdigit()));
    labels.len() > 1 && labels.iter().all(good) && !is_number
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_link(link: &str, web: bool) -> Option<(&'static str, Parts)> {
    let (what, query) = link.split_once('?')?;
    let kind = match what.trim_end_matches('/') {
        "proxy" => "mtproxy",
        "socks" => "socks5",
        "webproxy" => "web",
        _ => return None,
    };
    let mut parts = Parts::default();
    for (name, value) in form_urlencoded::parse(query.split('#').next().unwrap_or("").as_bytes()) {
        let value = value.into_owned();
        match &*name {
            "server" => parts.host = value,
            "host" if web || kind == "web" => parts.host = value,
            "port" => parts.port = Some(value),
            "user" => parts.user = value,
            "pass" => parts.password = value,
            "secret" => parts.secret = value.replace(' ', "+"),
            _ => {}
        }
    }
    Some((kind, parts))
}

fn from_url(kind: &str, rest: &str) -> Parts {
    let whole = rest.split(['/', '?', '#']).next().unwrap_or("");
    let (login, place) = rest.rsplit_once('@').map_or(("", whole), |(login, place)| (login, place.split(['/', '?', '#']).next().unwrap_or("")));
    let (host, port) = match place.rsplit_once(':') {
        Some((host, port)) if !port.contains(']') => (host, Some(port.to_string())),
        _ => (place, None),
    };
    let mut parts = Parts { host: host.to_string(), port, ..Parts::default() };
    if kind == "web" {
        let place = rest.rsplit_once('@').map_or(rest, |r| r.1).split(['?', '#']).next().unwrap_or("");
        parts.path = place.split_once('/').map_or("", |p| p.1).trim_end_matches('/').to_string();
    }
    if ["mtproxy", "web"].contains(&kind) {
        parts.secret = unescaped(login);
    } else {
        let (user, password) = login.split_once(':').unwrap_or((login, ""));
        (parts.user, parts.password) = (unescaped(user), unescaped(password));
    }
    parts
}

fn build(kind: &str, mut parts: Parts) -> Result<Proxy, String> {
    let (_, kind, usual) = *KINDS.iter().find(|k| k.0 == kind).ok_or(FORMS)?;
    if kind == Kind::Web {
        let (host, path) = web_place(&parts.host);
        parts.host = host;
        if parts.path.is_empty() {
            parts.path = path;
        }
        parts.secret = web_secret(&parts.secret);
        if !is_path(&parts.path) {
            return Err("the path of the web proxy is wrong".into());
        }
    }
    let host = parts.host.trim().trim_matches(['[', ']']).trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.len() > LONGEST_NAME || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b".:-_%".contains(&b)) {
        return Err(format!("the host of the proxy is missing or wrong, {FORMS}"));
    }
    let port = match parts.port.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
        Some(port) => port.parse().unwrap_or(0),
        None => usual,
    };
    if port == 0 {
        return Err("the proxy needs a port from 1 to 65535".into());
    }
    let mut proxy = Proxy { kind, host, port, login: None, secret: None, domain: None, path: parts.path };
    if matches!(kind, Kind::MtProxy | Kind::Web) {
        let (secret, domain) = read_secret(&parts.secret)?;
        if kind == Kind::Web && (domain.is_some() || !is_site(&proxy.host)) {
            return Err("a web proxy needs a host name with a dot in it and a secret that does not begin with ee".into());
        }
        (proxy.secret, proxy.domain) = (Some(secret), domain);
    } else if !parts.user.is_empty() || !parts.password.is_empty() {
        let long = parts.user.len() > LONGEST_NAME || parts.password.len() > LONGEST_NAME;
        if long || [&parts.user, &parts.password].iter().any(|t| t.contains(['\0', '\r', '\n'])) || matches!(kind, Kind::Http | Kind::Https) && parts.user.contains(':') {
            return Err("the login of the proxy is wrong".into());
        }
        proxy.login = Some((parts.user, parts.password));
    }
    Ok(proxy)
}

fn parse(text: &str) -> Result<Entry, String> {
    let text = text.trim();
    if text.eq_ignore_ascii_case(DIRECT) {
        return Ok(None);
    }
    let (scheme, rest) = text.split_once("://").unwrap_or(("https", text));
    let scheme = scheme.to_ascii_lowercase();
    let link = match &*scheme {
        "tg" => from_link(rest, false),
        "http" | "https" => {
            let rest = rest.strip_prefix("www.").unwrap_or(rest);
            rest.split_once('/').filter(|(site, _)| SITES.contains(site)).and_then(|(_, link)| from_link(link, false))
        }
        _ => None,
    };
    let (kind, parts) = match link {
        Some(found) => found,
        None if text.contains("://") => (&*scheme, from_url(&scheme, rest)),
        None => return Err(FORMS.into()),
    };
    build(kind, parts).map(|p| Some(Rc::new(p)))
}

fn from_object(given: &Value) -> Result<Entry, String> {
    let text = |names: &[&str]| names.iter().map(|n| &given[*n]).find(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string));
    let kind = text(&["scheme", "type"]).ok_or("the proxy needs a scheme")?.to_ascii_lowercase();
    if kind == DIRECT {
        return Ok(None);
    }
    let take = |names: &[&str]| text(names).unwrap_or_default();
    let parts = Parts {
        host: take(&["hostname", "host", "server"]),
        port: text(&["port"]),
        user: take(&["username", "user"]),
        password: take(&["password", "pass"]),
        secret: take(&["secret"]),
        path: take(&["path"]),
    };
    build(&kind, parts).map(|p| Some(Rc::new(p)))
}

pub fn read(given: &Value) -> Result<Vec<Entry>, String> {
    let mut out: Vec<Entry> = Vec::new();
    let found = match given {
        Value::Null => Vec::new(),
        Value::String(text) if text.trim_start().starts_with(['[', '{']) => return read(&serde_json::from_str(text).map_err(|_| FORMS)?),
        Value::String(text) => text.split_whitespace().map(parse).collect::<Result<_, _>>()?,
        Value::Array(all) => all.iter().map(read).collect::<Result<Vec<_>, _>>()?.concat(),
        Value::Object(_) => vec![from_object(given)?],
        _ => return Err(FORMS.into()),
    };
    for entry in found {
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    Ok(out)
}

pub fn link(entry: &Entry) -> String {
    let Some(proxy) = entry else { return DIRECT.into() };
    let safe = |text: &str| byte_serialize(text.as_bytes()).collect::<String>().replace('+', "%20");
    let login = match (&proxy.login, &proxy.secret) {
        (Some((user, password)), _) => format!("{}:{}@", safe(user), safe(password)),
        (_, Some(secret)) => {
            let start: &[u8] = if proxy.domain.is_some() { &[DISGUISED] } else if secret.padded { &[PADDED] } else { &[] };
            format!("{}@", hex(&[start, &secret.key, proxy.domain.as_deref().unwrap_or("").as_bytes()].concat()))
        }
        _ => String::new(),
    };
    let (kind, place) = proxy.shown();
    format!("{kind}://{login}{place}")
}

impl Proxy {
    fn shown(&self) -> (&'static str, String) {
        let kind = KINDS.iter().find(|k| k.1 == self.kind).map_or("", |k| k.0);
        let host = if self.host.contains(':') { format!("[{}]", self.host) } else { self.host.clone() };
        let path = if self.path.is_empty() { String::new() } else { format!("/{}", self.path) };
        (kind, format!("{host}:{}{path}", self.port))
    }

    pub fn is_whole_road(&self) -> bool {
        matches!(self.kind, Kind::MtProxy | Kind::Web)
    }
}

pub fn name(entry: &Entry) -> String {
    entry.as_ref().map_or(DIRECT.into(), |p| {
        let (kind, place) = p.shown();
        format!("{kind}://{place}")
    })
}

pub fn about(entry: &Entry) -> Value {
    let Some(proxy) = entry else { return json!({ "scheme": DIRECT }) };
    let mut out = json!({ "scheme": proxy.shown().0, "hostname": proxy.host, "port": proxy.port });
    if let Some((user, _)) = &proxy.login {
        out["username"] = user.as_str().into();
    }
    if !proxy.path.is_empty() {
        out["path"] = proxy.path.as_str().into();
    }
    if let Some(domain) = &proxy.domain {
        out["domain"] = domain.as_str().into();
    }
    out
}
