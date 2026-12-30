// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{forget, save, texts};
use crate::accounts::{Account, ApiError};
use crate::config::Limit;
use crate::files::source::Room;
use crate::methods::params::Params;
use crate::methods::{self, allowed};
use crate::server::http::read_params;
use crate::storage::Change;
use crate::utils::web::{trust_only, Address, INSIDE, Line, Trusted};
use crate::{engine, utils};
use bytes::Bytes;
use http_body_util::Full;
use hyper::header::{CONTENT_TYPE, RETRY_AFTER};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::rc::Rc;
use std::time::Duration;
use tokio::task::JoinSet;

const MOST: i64 = 1000;
const USUAL: i64 = 40;
const ANSWER_LIMIT: Duration = Duration::from_secs(60);
const AWAY_MAX: f64 = 5.0;
const WARN_EVERY: f64 = 60.0;
const REFUSED_MAX: f64 = 60.0;
const LONGEST_PAUSE: f64 = 3600.0;
const BIGGEST_PEM: usize = 1 << 20;
const BIGGEST_ANSWER: usize = 1 << 20;
const NOT_IN_ANSWERS: [&str; 5] = ["setwebhook", "deletewebhook", "close", "logout", "exportsessionstring"];

pub struct Hook {
    url: String,
    secret: String,
    most: usize,
    ip: Option<IpAddr>,
    pem: String,
    address: Address,
    own: Option<Trusted>,
    seen_ip: Cell<Option<IpAddr>>,
    error: RefCell<Option<(i64, String)>>,
    warned: Cell<f64>,
    failing: Cell<bool>,
    pub paused: Cell<bool>,
    pub flying: Cell<usize>,
}

enum Trouble {
    Away(String),
    Refused(String, f64),
}

#[derive(Default)]
struct Chat {
    ids: VecDeque<i64>,
    fails: i32,
}

impl Hook {
    fn new(about: &Value) -> Result<Self, String> {
        let text = |name: &str| about[name].as_str().unwrap_or("").to_string();
        let pem = text("pem");
        let ip = Some(text("ip")).filter(|ip| !ip.is_empty());
        Ok(Hook {
            address: Address::parse(&text("url"))?,
            url: text("url"),
            secret: text("secret"),
            most: about["most"].as_i64().unwrap_or(USUAL).clamp(1, MOST) as usize,
            ip: ip.map(|ip| ip.parse().map_err(|_| "invalid IP address specified")).transpose()?,
            own: if pem.is_empty() { None } else { Some(trust_only(&pem)?) },
            pem,
            seen_ip: Cell::new(None),
            error: RefCell::new(about["error"][0].as_i64().map(|at| (at, about["error"][1].as_str().unwrap_or("").to_string()))),
            warned: Cell::new(f64::NEG_INFINITY),
            failing: Cell::new(false),
            paused: Cell::new(false),
            flying: Cell::new(0),
        })
    }

    pub fn saved(about: &Value) -> Option<Rc<Self>> {
        if !about.is_object() {
            return None;
        }
        Hook::new(about).inspect_err(|e| crate::error!("a saved webhook cannot be used: {e}")).ok().map(Rc::new)
    }

    fn wanted(&self) -> Value {
        json!({ "url": self.url, "secret": self.secret, "most": self.most, "ip": self.ip.map(|ip| ip.to_string()), "pem": self.pem })
    }

    pub fn settings(&self) -> Value {
        let mut out = self.wanted();
        out["error"] = json!(*self.error.borrow());
        out
    }
}

pub async fn set(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let Some(url) = params.text("url") else { return Ok(remove(me, params)) };
    let secret = params.whole_text("secret_token").unwrap_or_default();
    if secret.len() > 256 {
        return Err(ApiError::bad("secret token is too long"));
    }
    if !secret.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return Err(ApiError::bad("secret token contains illegal characters"));
    }
    let kinds = allowed(params)?;
    let pem = match params.files.get("certificate") {
        Some(given) => String::from_utf8_lossy(&given.data.part(0, BIGGEST_PEM).await.map_err(ApiError::bad)?).into_owned(),
        None => params.whole_text("certificate").unwrap_or_default(),
    };
    let about = json!({ "url": url, "secret": secret, "most": params.int("max_connections"), "ip": params.text("ip_address"), "pem": pem });
    let hook = Rc::new(Hook::new(&about).map_err(|e| ApiError::bad(format!("bad webhook: {e}")))?);
    let trust = &me.app.trust;
    match hook.ip {
        None => drop(hook.address.find(trust).await.map_err(|e| ApiError::bad(format!("bad webhook: {e}")))?),
        Some(ip) if !trust.allows(ip) => return Err(ApiError::bad(format!("bad webhook: {INSIDE}"))),
        Some(_) => {}
    }
    if params.flag("drop_pending_updates") {
        forget(me, i64::MAX);
    }
    if let Some(kinds) = kinds {
        me.inbox.borrow_mut().allow(kinds);
    }
    let same = me.inbox.borrow().hook.as_ref().is_some_and(|old| old.wanted() == hook.wanted());
    if !same {
        me.inbox.borrow_mut().set_hook(Some(hook));
        begin(me);
        crate::notice!("[{}] the updates now go to a webhook", me.id);
    }
    save(me);
    Ok(true.into())
}

pub fn remove(me: &Account, params: &Params) -> Value {
    if params.flag("drop_pending_updates") {
        forget(me, i64::MAX);
    }
    if me.inbox.borrow().hook.is_some() {
        me.inbox.borrow_mut().set_hook(None);
        crate::notice!("[{}] the webhook was removed", me.id);
    }
    save(me);
    true.into()
}

pub fn about(me: &Account) -> Value {
    let inbox = me.inbox.borrow();
    let mut out = json!({ "url": "", "has_custom_certificate": false, "pending_update_count": inbox.waiting() });
    if let Some(hook) = &inbox.hook {
        out["url"] = hook.url.as_str().into();
        out["has_custom_certificate"] = hook.own.is_some().into();
        if let Some((at, text)) = &*hook.error.borrow() {
            out["last_error_date"] = (*at).into();
            out["last_error_message"] = text.as_str().into();
        }
        out["max_connections"] = hook.most.into();
        if let Some(ip) = hook.ip.or(hook.seen_ip.get()) {
            out["ip_address"] = ip.to_string().into();
        }
    }
    if !inbox.allowed().is_empty() {
        out["allowed_updates"] = inbox.allowed().into();
    }
    out
}

pub fn begin(me: &Rc<Account>) {
    let hook = me.inbox.borrow().hook.clone();
    if let Some(hook) = hook {
        tokio::task::spawn_local(run(me.clone(), hook));
    }
}

fn is_current(me: &Account, hook: &Rc<Hook>) -> bool {
    !me.closed.get() && me.inbox.borrow().hook.as_ref().is_some_and(|h| Rc::ptr_eq(h, hook))
}

async fn run(me: Rc<Account>, hook: Rc<Hook>) {
    let wake = me.inbox.borrow().wake.clone();
    crate::info!("[{}] the webhook on {}:{} gets the updates, {} are waiting", me.id, hook.address.host, hook.address.port, me.inbox.borrow().waiting());
    let lines: Rc<RefCell<Vec<Line>>> = Rc::default();
    let mut chats: HashMap<i64, Chat> = HashMap::new();
    let (mut ready, mut later): (VecDeque<i64>, Vec<(f64, i64)>) = Default::default();
    let (mut seen, mut away, mut away_until) = (0, 0, 0.0);
    let mut flying = JoinSet::new();
    loop {
        let woken = wake.notified();
        tokio::pin!(woken);
        woken.as_mut().enable();
        if !is_current(&me, &hook) {
            hook.flying.set(0);
            return;
        }
        for (id, chat) in me.inbox.borrow().after(seen) {
            seen = id;
            let line = chats.entry(chat).or_default();
            line.ids.push_back(id);
            if line.ids.len() == 1 {
                ready.push_back(chat);
            }
        }
        let now = utils::now();
        later.retain(|(at, chat)| {
            if *at <= now {
                ready.push_back(*chat);
            }
            *at > now
        });
        let most = if away > 0 { 1 } else { hook.most.min(me.meter.get(Limit::WebhookConnections) as usize) };
        while !hook.paused.get() && !me.meter.blocked.get() && now >= away_until && flying.len() < most {
            let Some(chat) = ready.pop_front() else { break };
            let Some(id) = chats.get(&chat).and_then(|c| c.ids.front().copied()) else { continue };
            let Some(wanted) = me.inbox.borrow().one(id) else {
                finished(&mut chats, &mut ready, chat);
                continue;
            };
            let (me, hook, lines) = (me.clone(), hook.clone(), lines.clone());
            flying.spawn_local(async move {
                let began = utils::now();
                let result = match texts(&me, vec![wanted]).await.map(|mut t| t.pop()) {
                    Ok(Some((_, text))) => deliver(&me, &hook, &lines, text).await,
                    Ok(None) => Ok(()),
                    Err(e) => Err(Trouble::Refused(e.text, 0.0)),
                };
                if result.is_ok() {
                    crate::debug!("[{}] the webhook took update {id} in {:.0} ms", me.id, (utils::now() - began) * 1000.0);
                }
                (chat, id, result)
            });
        }
        hook.flying.set(flying.len());
        let next = later.iter().map(|l| l.0).fold(f64::INFINITY, f64::min).min(if away_until > now { away_until } else { f64::INFINITY });
        let done = tokio::select! {
            done = flying.join_next(), if !flying.is_empty() => done,
            _ = woken => None,
            _ = engine::pause((next - now).min(LONGEST_PAUSE)) => None,
        };
        let Some(Ok((chat, id, result))) = done else { continue };
        let now = utils::now();
        match result {
            Ok(()) => {
                (away, away_until) = (0, 0.0);
                if hook.failing.replace(false) {
                    crate::notice!("[{}] the webhook takes the updates again", me.id);
                }
                if me.inbox.borrow_mut().delivered(id) {
                    me.inbox.borrow_mut().pending.push(Change::Delivered(id));
                    save(&me);
                }
                finished(&mut chats, &mut ready, chat);
            }
            Err(Trouble::Away(why)) => {
                ready.push_front(chat);
                if now >= away_until {
                    away += 1;
                    away_until = now + (0.1 * 2f64.powi(away.min(10))).min(AWAY_MAX);
                    complain(&me, &hook, why, away);
                }
            }
            Err(Trouble::Refused(why, wait)) => {
                (away, away_until) = (0, 0.0);
                let line = chats.entry(chat).or_default();
                line.fails += 1;
                let pause = if wait > 0.0 { wait.min(LONGEST_PAUSE) } else { 2f64.powi(line.fails.min(10) - 1).min(REFUSED_MAX) };
                later.push((now + pause, chat));
                complain(&me, &hook, why, line.fails);
            }
        }
    }
}

fn finished(chats: &mut HashMap<i64, Chat>, ready: &mut VecDeque<i64>, chat: i64) {
    let Some(line) = chats.get_mut(&chat) else { return };
    line.ids.pop_front();
    line.fails = 0;
    if line.ids.is_empty() {
        chats.remove(&chat);
    } else {
        ready.push_back(chat);
    }
}

fn complain(me: &Account, hook: &Hook, why: String, times: i32) {
    if times > 1 && (times as u32).is_power_of_two() && utils::now() - hook.warned.get() > WARN_EVERY {
        hook.warned.set(utils::now());
        crate::warning!("[{}] the webhook does not take an update ({why}), trying again", me.id);
        hook.failing.set(true);
    } else {
        crate::info!("[{}] the webhook did not take an update, try {times}: {why}", me.id);
    }
    *hook.error.borrow_mut() = Some((utils::wall() as i64, why));
    me.inbox.borrow_mut().touch();
    save(me);
}

async fn deliver(me: &Rc<Account>, hook: &Hook, lines: &RefCell<Vec<Line>>, text: String) -> Result<(), Trouble> {
    let text = Bytes::from(text);
    loop {
        let known = lines.borrow_mut().pop();
        let used = known.is_some();
        let mut line = match known {
            Some(line) => line,
            None => {
                let (line, ip) = hook.address.open(hook.ip, &me.app.trust, hook.own.clone()).await.map_err(Trouble::Away)?;
                hook.seen_ip.set(Some(ip));
                line
            }
        };
        if line.ready().await.is_err() {
            if used {
                continue;
            }
            return Err(Trouble::Away("the webhook closed the connection".into()));
        }
        let mut request = hook.address.request("POST").header(CONTENT_TYPE, "application/json");
        if !hook.secret.is_empty() {
            request = request.header("X-Telegram-Bot-Api-Secret-Token", &hook.secret);
        }
        let request = request.body(Full::new(text.clone())).map_err(|e| Trouble::Refused(e.to_string(), 0.0))?;
        let response = match tokio::time::timeout(ANSWER_LIMIT, line.send_request(request)).await {
            Err(_) => return Err(Trouble::Refused("read timeout expired".into(), 0.0)),
            Ok(Err(_)) if used => continue,
            Ok(Err(e)) => return Err(Trouble::Refused(format!("webhook connection closed ({e})"), 0.0)),
            Ok(Ok(response)) => response,
        };
        let (head, mut body) = response.into_parts();
        let wait = head.headers.get(RETRY_AFTER).and_then(|v| v.to_str().ok()?.trim().parse::<f64>().ok()).unwrap_or(0.0);
        if let Ok(answer) = tokio::time::timeout(ANSWER_LIMIT, read_params("", &head.headers, &mut body, Room::small(BIGGEST_ANSWER))).await {
            lines.borrow_mut().push(line);
            if let Some(params) = answer.ok().filter(|_| head.status.is_success()) {
                obey(me, params);
            }
        }
        if head.status.is_success() {
            return Ok(());
        }
        return Err(Trouble::Refused(format!("wrong response from the webhook: {}", head.status), wait));
    }
}

fn obey(me: &Rc<Account>, mut params: Params) {
    let Some(method) = params.text("method").map(|m| m.to_ascii_lowercase()) else { return };
    if method.starts_with("get") || NOT_IN_ANSWERS.contains(&method.as_str()) {
        crate::info!("[{}] {} cannot be used in a webhook's answer", me.id, crate::utils::log::short(&method));
        return;
    }
    params.all.remove("method");
    let failed = |me: &Account, method: &str, e: ApiError| {
        let level = if me.app.cfg().public { crate::utils::log::INFO } else { crate::utils::log::WARNING };
        let method: String = method.chars().take(50).collect();
        crate::utils::log::write(level, format!("[{}] {method} from a webhook's answer failed: {}", me.id, e.text));
    };
    let pass = match me.enter() {
        Ok(pass) => pass,
        Err(e) => return failed(me, &method, e),
    };
    let me = me.clone();
    let work: std::pin::Pin<Box<dyn std::future::Future<Output = ()>>> = Box::pin(async move {
        let _pass = pass;
        if let Err(e) = methods::run(&me, &method, params).await {
            failed(&me, &method, e);
        }
    });
    tokio::task::spawn_local(work);
}
