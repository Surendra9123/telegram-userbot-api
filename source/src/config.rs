// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::engine::network::framing::Shape;
use crate::engine::network::proxy::{read, Entry};
use crate::utils::log;
use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;

pub const LIMITS: usize = 13;
pub type Limits = [u64; LIMITS];

#[derive(Clone, Copy)]
pub enum Limit {
    Updates,
    UpdatesMb,
    UpdatesHours,
    RequestsPerSecond,
    RequestsAtOnce,
    MessagesPerMinute,
    UploadMb,
    DownloadMb,
    WebhookConnections,
    KnownPeople,
    KnownPeopleDays,
    CacheSeconds,
    CacheMb,
}

struct Rule {
    name: &'static str,
    usual: &'static str,
    public: &'static str,
    range: (u64, u64),
    about: &'static str,
}

const MANY: u64 = 1_000_000_000;
const ONLY_AT_START: [&str; 4] = ["API_ID", "API_HASH", "LISTEN", "PORT"];
const SECRET: [&str; 4] = ["API_HASH", "PROXY", "ADMIN_KEY", "LOGIN_KEY"];
const LOG_LEVEL: &str = "LOG_LEVEL";
pub const LEVEL_NAMES: &str = "debug, info, notice, warning or error";
const LEVELS: [(&str, u8); 5] = [("debug", log::DEBUG), ("info", log::INFO), ("notice", log::NOTICE), ("warning", log::WARNING), ("error", log::ERROR)];

const fn number(name: &'static str, usual: &'static str, public: &'static str, range: (u64, u64), about: &'static str) -> Rule {
    Rule { name, usual, public, range, about }
}

const fn word(name: &'static str, usual: &'static str, public: &'static str, about: &'static str) -> Rule {
    Rule { name, usual, public, range: (0, 0), about }
}

const PER_ACCOUNT: [Rule; LIMITS] = [
    number("MAX_UPDATES", "100000", "10000", (1, 10_000_000), "Updates that wait to be collected. When there is no room, new ones are dropped."),
    number("MAX_UPDATES_MB", "128", "16", (1, 100_000), "Their size."),
    number("UPDATES_HOURS", "24", "24", (1, 8760), "How long they wait."),
    number("REQUESTS_PER_SECOND", "0", "30", (0, MANY), "Requests to this API."),
    number("REQUESTS_AT_ONCE", "0", "50", (0, MANY), "Requests, uploads and downloads that run at the same time."),
    number("MESSAGES_PER_MINUTE", "0", "60", (0, MANY), "Messages sent, also through raw methods and webhook answers."),
    number("MAX_UPLOAD_MB", "4000", "50", (1, 4000), "Biggest file to send."),
    number("MAX_DOWNLOAD_MB", "4000", "50", (1, 4000), "Biggest file to download."),
    number("WEBHOOK_CONNECTIONS", "1000", "10", (1, 1000), "Most connections to one webhook."),
    number("KNOWN_PEOPLE", "30000", "10000", (100, 10_000_000), "People an account remembers. Those not seen for the longest time are forgotten first."),
    number("KNOWN_PEOPLE_DAYS", "90", "90", (0, 36500), "Days a person or chat is remembered after it was last seen."),
    number("CACHE_SECONDS", "10", "10", (0, 3600), "How long an answer about a chat, member, topic or sticker set is given again without asking Telegram. With 0 it is asked every time."),
    number("CACHE_MB", "4", "1", (1, 1000), "Size of these answers. The oldest are forgotten first."),
];

const PROGRAM: [Rule; 11] = [
    word("API_ID", "", "", "From my.telegram.org."),
    word("API_HASH", "", "", "From my.telegram.org."),
    word("LISTEN", "127.0.0.1", "127.0.0.1", "Address to listen on. Any other than 127.0.0.1 or ::1 needs PUBLIC=yes."),
    number("PORT", "8090", "8090", (1, 65535), "Port to listen on."),
    number("CONNECTIONS", "2", "1", (1, 10), "Connections to Telegram per account."),
    word("PROXY", "", "", "Proxies to Telegram, separated by spaces. Of several, the quickest that works is used, and another one when it fails. Possible are socks5://user:password@host:port, socks4://, http://, https://, mtproxy://secret@host:port, web://secret@host, tg:// and t.me links, and direct."),
    word("TRANSPORT", "abridged", "abridged", "How packets are packed on the way to Telegram: abridged, intermediate, padded, full, obfuscated_abridged, obfuscated_intermediate or obfuscated_padded."),
    word("PUBLIC", "no", "no", "With yes, strangers may use this server. It then takes the careful values given in brackets below."),
    word("LOCAL_FILES", "yes", "no", "Accounts may send files of this server with file:///path."),
    word("LOCAL_ADDRESSES", "yes", "no", "Webhooks and links may point to this server and its private network."),
    word("ADMIN_KEY", "", "", "Opens the admin methods under /admin<key>/. It needs 20 or more letters and digits. Without it they are closed."),
];

const LOGINS: [Rule; 6] = [
    word("NEW_ACCOUNTS", "yes", "yes", "With no, only accounts that are already here may log in."),
    word("LOGIN_KEY", "", "", "If it is set, /login wants it as key=..."),
    word("SESSION_STRINGS", "yes", "no", "Accounts may take their login with them as a session string, with exportSessionString."),
    number("MAX_ACCOUNTS", "0", "1000", (0, MANY), "Accounts on this server."),
    number("LOGINS_PER_HOUR", "0", "100", (0, MANY), "Logins that may be started."),
    number("LOGINS_AT_ONCE", "20", "100", (1, 10_000), "Unfinished logins."),
];

const SERVER: [Rule; 7] = [
    number("HTTP_CONNECTIONS", "0", "2000", (0, MANY), "Open connections to this API."),
    number("ADDRESS_CONNECTIONS", "0", "100", (0, MANY), "Open connections from one IP address (one /64 network for IPv6). This server itself is not counted."),
    number("MIN_FREE_DISK_MB", "0", "1000", (0, MANY), "If less is free, new updates and big uploads are not stored."),
    word("LOG_LEVEL", "info", "notice", "One of debug, info, notice, warning and error. With debug there is a line for every request and update."),
    number("LOG_MAX_MB", "10", "10", (1, 100_000), "Size of userbot_api.log before a new one is begun."),
    number("LOG_BACKUPS", "5", "5", (0, 100), "Older logs that are kept."),
    word("LOG_SCREEN", "yes", "yes", "Show the log in the terminal too."),
];

const PARTS: [(&str, &[Rule]); 4] = [
    ("Program", &PROGRAM),
    ("Logins (0 = no limit)", &LOGINS),
    ("Every account (0 = no limit). The admin method setLimits sets other values for one account.", &PER_ACCOUNT),
    ("Server and log (0 = no limit)", &SERVER),
];

#[derive(Clone, PartialEq)]
pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub listen: IpAddr,
    pub port: u16,
    pub connections: usize,
    pub entries: Vec<Entry>,
    pub shape: Shape,
    pub public: bool,
    pub local_files: bool,
    pub local_addresses: bool,
    pub admin_key: String,
    pub new_accounts: bool,
    pub login_key: String,
    pub session_strings: bool,
    pub max_accounts: u64,
    pub logins_per_hour: u64,
    pub logins_at_once: u64,
    pub http_connections: u64,
    pub address_connections: u64,
    pub min_free_disk: u64,
    pub log_level: u8,
    pub odd_level: Option<String>,
    pub log_bytes: u64,
    pub log_backups: u32,
    pub log_screen: bool,
    pub limits: Limits,
    pub given: BTreeMap<String, String>,
}

struct Given<'a> {
    path: &'a str,
    found: HashMap<String, String>,
    public: bool,
}

impl Given<'_> {
    fn text(&mut self, name: &str) -> (String, (u64, u64)) {
        let rule = PARTS.iter().flat_map(|p| p.1).find(|r| r.name == name).expect("a setting of the table");
        let usual = if self.public { rule.public } else { rule.usual };
        (self.found.remove(name).filter(|v| !v.is_empty()).unwrap_or_else(|| usual.to_string()), rule.range)
    }

    fn number(&mut self, name: &str) -> Result<u64, String> {
        let (text, (least, most)) = self.text(name);
        text.parse().ok().filter(|n| (least..=most).contains(n)).ok_or_else(|| format!("{}: {name} must be a number from {least} to {most}.", self.path))
    }

    fn yes(&mut self, name: &str) -> Result<bool, String> {
        match self.text(name).0.to_ascii_lowercase().as_str() {
            "yes" | "true" | "on" | "1" => Ok(true),
            "no" | "false" | "off" | "0" => Ok(false),
            _ => Err(format!("{}: {name} must be yes or no.", self.path)),
        }
    }

    fn key(&mut self, name: &str, least: usize) -> Result<String, String> {
        let text = self.text(name).0;
        let good = text.is_empty() || text.len() >= least && text.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
        if good { Ok(text) } else { Err(format!("{}: {name} needs at least {least} letters and digits; - and _ are allowed.", self.path)) }
    }
}

fn level_of(text: &str) -> Option<u8> {
    let name = match text.to_ascii_lowercase().as_str() {
        "warn" => "warning".to_string(),
        "critical" | "fatal" => "error".into(),
        other => other.to_string(),
    };
    LEVELS.iter().find(|l| l.0 == name).map(|l| l.1)
}

pub fn load(path: &str, piped: bool) -> Result<Config, String> {
    let text = match std::fs::read_to_string(path) {
        Err(e) if piped && e.kind() == std::io::ErrorKind::NotFound => String::new(),
        text => text.map_err(|e| format!("{path} cannot be read: {e}."))?,
    };
    let mut found = HashMap::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (name, value) = line.split_once('=').ok_or_else(|| format!("{path}: this line has no \"=\": {}", line.chars().take(20).collect::<String>()))?;
        found.insert(name.trim().to_string(), value.trim().trim_matches(['"', '\'']).to_string());
    }
    let outside = |name: &str| std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| piped && !v.is_empty());
    found.extend(["API_ID", "API_HASH"].into_iter().filter_map(|name| Some((name.to_string(), outside(name)?))));
    let mut odd_level = None;
    if let Some(level) = outside(LOG_LEVEL).filter(|_| found.get(LOG_LEVEL).is_none_or(String::is_empty)) {
        match level_of(&level) {
            Some(_) => drop(found.insert(LOG_LEVEL.into(), level)),
            None => odd_level = Some(level),
        }
    }
    #[cfg(feature = "fake")]
    if let Ok(level) = std::env::var("TEST_LOG") {
        found.entry("LOG_LEVEL".to_string()).or_insert(level);
    }
    let all: BTreeMap<String, String> = found.iter().filter(|(_, value)| !value.is_empty()).map(|(name, value)| (name.clone(), value.clone())).collect();
    #[cfg(feature = "fake")]
    if std::env::var("TEST_CACHE").is_err() {
        found.entry("CACHE_SECONDS".to_string()).or_insert_with(|| "0".into());
    }
    let mut given = Given { path, found, public: false };
    let public = given.yes("PUBLIC")?;
    given.public = public;
    let (api_id, api_hash) = (given.text("API_ID").0, given.text("API_HASH").0);
    let later = piped && api_id.is_empty() && api_hash.is_empty();
    let api_id = if later { 0 } else { api_id.parse().map_err(|_| format!("{path}: API_ID must be the number from my.telegram.org."))? };
    let api_hash = Some(api_hash).filter(|v| later || v.len() == 32).ok_or_else(|| format!("{path}: API_HASH must be the 32 letters from my.telegram.org."))?;
    let listen: IpAddr = given.text("LISTEN").0.parse().map_err(|_| format!("{path}: LISTEN must be an IP address."))?;
    if !listen.is_loopback() && !public {
        return Err(format!("{path}: LISTEN={listen} lets others reach this server; that needs PUBLIC=yes."));
    }
    let level = given.text(LOG_LEVEL).0;
    let mut limits = [0; LIMITS];
    for (place, rule) in limits.iter_mut().zip(&PER_ACCOUNT) {
        *place = given.number(rule.name)?;
    }
    let config = Config {
        api_id,
        api_hash,
        listen,
        port: given.number("PORT")? as u16,
        connections: given.number("CONNECTIONS")? as usize,
        entries: read(&given.text("PROXY").0.into()).map_err(|e| format!("{path}: PROXY: {e}"))?,
        shape: Shape::named(&given.text("TRANSPORT").0).map_err(|e| format!("{path}: {e}"))?,
        public,
        local_files: given.yes("LOCAL_FILES")?,
        local_addresses: given.yes("LOCAL_ADDRESSES")?,
        admin_key: given.key("ADMIN_KEY", 20)?,
        new_accounts: given.yes("NEW_ACCOUNTS")?,
        login_key: given.key("LOGIN_KEY", 8)?,
        session_strings: given.yes("SESSION_STRINGS")?,
        max_accounts: given.number("MAX_ACCOUNTS")?,
        logins_per_hour: given.number("LOGINS_PER_HOUR")?,
        logins_at_once: given.number("LOGINS_AT_ONCE")?,
        http_connections: given.number("HTTP_CONNECTIONS")?,
        address_connections: given.number("ADDRESS_CONNECTIONS")?,
        min_free_disk: given.number("MIN_FREE_DISK_MB")? << 20,
        log_level: level_of(&level).ok_or_else(|| format!("{path}: LOG_LEVEL must be {LEVEL_NAMES}."))?,
        odd_level,
        log_bytes: given.number("LOG_MAX_MB")? << 20,
        log_backups: given.number("LOG_BACKUPS")? as u32,
        log_screen: given.yes("LOG_SCREEN")? && !piped,
        limits,
        given: all,
    };
    match given.found.keys().min() {
        Some(odd) => Err(format!("{path}: unknown setting {odd}.")),
        None => Ok(config),
    }
}

impl Config {
    pub fn fixed_as(&mut self, old: &Config) -> bool {
        let same = (self.api_id, &self.api_hash, self.listen, self.port) == (old.api_id, &old.api_hash, old.listen, old.port);
        (self.api_id, self.listen, self.port) = (old.api_id, old.listen, old.port);
        self.api_hash.clone_from(&old.api_hash);
        for name in ONLY_AT_START {
            match old.given.get(name) {
                Some(value) => self.given.insert(name.into(), value.clone()),
                None => self.given.remove(name),
            };
        }
        same
    }

    pub fn changes(&self, old: &BTreeMap<String, String>) -> String {
        let names = old.keys().chain(self.given.keys().filter(|n| !old.contains_key(*n))).filter(|n| old.get(*n) != self.given.get(*n));
        let shown = names.map(|name| match self.given.get(name) {
            _ if SECRET.contains(&name.as_str()) => name.clone(),
            Some(value) => format!("{name}={value}"),
            None => format!("{name} as usual"),
        });
        shown.collect::<Vec<_>>().join(", ")
    }
}

pub fn limit_names() -> impl Iterator<Item = String> {
    PER_ACCOUNT.iter().map(|r| r.name.to_ascii_lowercase())
}

pub fn limit_range(place: usize) -> (u64, u64) {
    PER_ACCOUNT[place].range
}

pub fn template() -> String {
    let mut out = String::from("# Settings of the Userbot API. The file belongs at data/.env, inside the userbot_api folder.\n# The first `bash start` creates it. By hand: mkdir -p data && cp .env.example data/.env\n#\n# A line with # in front is not used; the value in it is the usual one.\n# Changes are taken over within seconds. Only LISTEN, PORT, API_ID and API_HASH need a restart.\n");
    for (title, rules) in PARTS {
        out.push_str(&format!("\n# {title}\n"));
        for rule in rules {
            let careful = if rule.usual == rule.public { String::new() } else { format!(" [{}]", rule.public) };
            let off = if rule.name.starts_with("API_") { "" } else { "#" };
            out.push_str(&format!("# {}{careful}\n{off}{}={}\n", rule.about, rule.name, rule.usual));
        }
    }
    out
}
