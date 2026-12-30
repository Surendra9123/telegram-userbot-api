// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::framing::Secret;
use super::Address;
use crate::constants::network::{ADDRESSES_ASK_AGAIN, ADDRESSES_LATEST, ADDRESSES_SOONEST};
use crate::constants::telegram::{PORTS, TEST_SERVERS};
use crate::schema::encode::from_base64;
use crate::utils;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::net::IpAddr;

#[derive(Clone, PartialEq)]
pub struct Target {
    pub address: Address,
    pub media: bool,
    pub hidden: bool,
    pub secret: Option<Secret>,
    pub fixed: bool,
}

struct Place {
    dc: i32,
    six: bool,
    target: Target,
}

struct Known {
    date: i64,
    expires: i64,
    options: Vec<Value>,
    places: Vec<Place>,
    ask_at: f64,
}

const NOTHING: Known = Known { date: 0, expires: 0, options: Vec::new(), places: Vec::new(), ask_at: f64::NEG_INFINITY };

thread_local! {
    static KNOWN: RefCell<[Known; 2]> = const { RefCell::new([NOTHING; 2]) };
}

fn known<T>(test: bool, look: impl FnOnce(&mut Known) -> T) -> T {
    KNOWN.with_borrow_mut(|all| look(&mut all[usize::from(test)]))
}

fn usual(dc: i32, six: bool) -> &'static [&'static str] {
    match (dc, six) {
        (1, false) => &["149.154.175.53", "149.154.175.50"],
        (2, false) => &["149.154.167.51", "95.161.76.100"],
        (3, false) => &["149.154.175.100"],
        (4, false) => &["149.154.167.91"],
        (5, false) => &["91.108.56.130", "149.154.171.5"],
        (10_001, false) => &["149.154.175.10"],
        (10_002, false) => &["149.154.167.40"],
        (10_003, false) => &["149.154.175.117"],
        (1, true) => &["2001:b28:f23d:f001::a"],
        (2, true) => &["2001:67c:4e8:f002::a"],
        (3, true) => &["2001:b28:f23d:f003::a"],
        (4, true) => &["2001:67c:4e8:f004::a"],
        (5, true) => &["2001:b28:f23f:f005::a"],
        (10_001, true) => &["2001:b28:f23d:f001::e"],
        (10_002, true) => &["2001:67c:4e8:f002::e"],
        (10_003, true) => &["2001:b28:f23d:f003::e"],
        _ => &[],
    }
}

impl Target {
    pub fn plain(address: Address) -> Self {
        Target { address, media: false, hidden: false, secret: None, fixed: false }
    }
}

fn place(test: bool, option: &Value) -> Option<Place> {
    let ip: IpAddr = option["ip_address"].as_str()?.parse().ok()?;
    let port = option["port"].as_u64().and_then(|p| u16::try_from(p).ok()).filter(|p| *p > 0)?;
    let secret = match option["secret"].as_str().map(from_base64) {
        None => None,
        Some(data) => Some(Secret::read(&data?)?),
    };
    let dc = option["id"].as_i64().and_then(|n| i32::try_from(n).ok()).filter(|n| (1..TEST_SERVERS).contains(n))?;
    let is = |name: &str| option[name] == true;
    let target = Target { address: (ip.to_string(), port), media: is("media_only"), hidden: is("tcpo_only"), secret, fixed: is("static") };
    (!is("cdn")).then_some(Place { dc: if test { TEST_SERVERS + dc } else { dc }, six: ip.is_ipv6(), target })
}

fn note(test: bool, book: &mut Known) {
    book.places = book.options.iter().filter_map(|o| place(test, o)).collect();
}

pub fn is_home(dc: i32) -> bool {
    !usual(dc, false).is_empty() || known(dc > TEST_SERVERS, |book| book.places.iter().any(|p| p.dc == dc))
}

pub fn targets(dc: i32, six: bool, bulk: bool) -> Vec<Target> {
    let mut out: Vec<Target> = known(dc > TEST_SERVERS, |book| book.places.iter().filter(|p| p.dc == dc && p.six == six && (bulk || !p.target.media)).map(|p| p.target.clone()).collect());
    out.sort_by_key(|t| !t.media);
    for port in PORTS {
        for ip in usual(dc, six) {
            if !out.iter().any(|t| t.address.0 == *ip && t.address.1 == port) {
                out.push(Target::plain((ip.to_string(), port)));
            }
        }
    }
    out
}

pub fn has_media(dc: i32) -> bool {
    known(dc > TEST_SERVERS, |book| book.places.iter().any(|p| p.dc == dc && p.target.media))
}

pub fn learn(test: bool, config: &Value) -> bool {
    let options = config["dc_options"].as_array().cloned().unwrap_or_default();
    known(test, |book| {
        let (date, expires) = (config["date"].as_i64().unwrap_or(0), config["expires"].as_i64().unwrap_or(0));
        if options.is_empty() || date < book.date {
            return false;
        }
        (book.date, book.expires, book.options) = (date, expires, options);
        book.ask_at = utils::now() + (book.expires as f64 - utils::wall().max(date as f64)).clamp(ADDRESSES_SOONEST, ADDRESSES_LATEST);
        note(test, book);
        crate::debug!("[Telegram] {} addresses of the data centers are known.", book.places.len());
        !book.places.is_empty()
    })
}

pub fn learn_more(test: bool, options: &Value) {
    let new = options.as_array().cloned().unwrap_or_default();
    let same = |a: &Value, b: &Value| ["id", "ip_address", "port", "media_only"].iter().all(|n| a[*n] == b[*n]);
    known(test, |book| {
        if new.iter().all(|n| book.options.contains(n)) {
            return;
        }
        book.options.retain(|old| !new.iter().any(|n| same(n, old)));
        book.options.splice(0..0, new);
        book.ask_at = f64::NEG_INFINITY;
        note(test, book);
        crate::info!("[Telegram] Telegram has changed the addresses of its data centers; {} are known now.", book.places.len());
    });
}

pub fn ask_again(test: bool) {
    known(test, |book| book.ask_at = f64::NEG_INFINITY);
}

pub fn is_due(test: bool) -> bool {
    known(test, |book| {
        let due = utils::now() >= book.ask_at;
        if due {
            book.ask_at = utils::now() + ADDRESSES_ASK_AGAIN;
        }
        due
    })
}

pub fn on_paper(test: bool) -> String {
    known(test, |book| json!({ "date": book.date, "expires": book.expires, "dc_options": book.options }).to_string())
}
