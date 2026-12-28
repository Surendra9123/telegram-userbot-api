// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod password;
pub mod peers;
pub mod signin;

use crate::config::{Config, Limit};
use crate::engine::crypt::Key;
use crate::engine::pool::{Plan, Pool};
use crate::engine::session::{Event, Kind as Way};
use crate::engine::Failure;
use crate::files::Files;
use crate::limits::{Meter, Rate};
use crate::schema::encode::{Book, Side, Trouble};
use crate::schema::{Def, Kind, Schema};
use crate::store::{Change, Saved, Store, Vault};
use crate::methods::message::{convert, scheduled};
use crate::updates::{self, Inbox, Ticket};
use crate::util;
use crate::web::Trust;
use peers::Peers;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::mpsc;

pub const LIMIT: f64 = 30.0;
const NAMES_AT_ONCE: usize = 10;
const DIALOGS_PAUSE: f64 = 60.0;
const DIALOG_PAGES: usize = 5;
const SETTLE_LOOK: f64 = 0.005;
const REFUSED_PAUSE: (f64, f64) = (2.0, 30.0);
const REMIND_EVERY: f64 = 600.0;
const DATES_EVERY: f64 = if cfg!(feature = "fake") { 1.0 } else { 3600.0 };
const DATES_AGAIN: f64 = 5.0;

pub struct App {
    pub settings: RefCell<Rc<Config>>,
    pub schema: Schema,
    pub vault: Vault,
    pub hello: Rc<Vec<u8>>,
    pub accounts: RefCell<HashMap<String, Rc<Account>>>,
    pub logins: RefCell<HashMap<String, Rc<signin::Login>>>,
    pub trust: Trust,
    pub login_rate: RefCell<Rate>,
    pub disk_is_full: Cell<bool>,
    pub began: f64,
}

pub struct Account {
    pub app: Rc<App>,
    pub id: i64,
    pub token: String,
    pub store: Store,
    dc: Cell<i32>,
    key: RefCell<Rc<Key>>,
    pool: RefCell<Rc<Pool>>,
    pub peers: RefCell<Peers>,
    pub inbox: RefCell<Inbox>,
    pub files: Files,
    pub gone: RefCell<Option<String>>,
    pub closed: Cell<bool>,
    events: mpsc::UnboundedSender<Event>,
    pub meter: Meter,
    dialogs_at: tokio::sync::Mutex<f64>,
    refused_at: Cell<f64>,
    refused_last: Cell<f64>,
    reminded: Cell<f64>,
    resting: Cell<Option<[u8; 8]>>,
    dates_at: Cell<f64>,
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub code: u16,
    pub text: String,
    pub wait: u32,
}

impl ApiError {
    pub fn new(code: u16, text: impl Into<String>) -> Self {
        ApiError { code, text: text.into(), wait: 0 }
    }

    pub fn bad(text: impl std::fmt::Display) -> Self {
        ApiError::new(400, format!("Bad Request: {text}"))
    }
}

impl From<Failure> for ApiError {
    fn from(e: Failure) -> Self {
        let wait = e.wait();
        if wait > 0 {
            return ApiError { code: 429, text: format!("Too Many Requests: retry after {wait}"), wait };
        }
        match &e {
            Failure::Refused(401, text) => ApiError::new(401, format!("Unauthorized: {text}")),
            Failure::Refused(403, text) => ApiError::new(403, format!("Forbidden: {text}")),
            Failure::Refused(code, text) if *code >= 500 => ApiError::new(500, format!("Internal Server Error: Telegram answered {text}")),
            Failure::Refused(_, text) => ApiError::bad(text),
            Failure::KeyLost(_) => ApiError::new(401, format!("Unauthorized: {e}")),
            Failure::Timeout => ApiError::new(504, format!("Gateway Timeout: {e}")),
            Failure::Unsure => ApiError::new(500, format!("Internal Server Error: {e}")),
            _ => ApiError::new(503, format!("Service Unavailable: {e}")),
        }
    }
}

fn login_command() -> String {
    let data = std::env::current_dir().unwrap_or_default();
    data.parent().unwrap_or(&data).join("login").display().to_string()
}

fn result_of(schema: &Schema, def: &Def, params: &Value) -> Kind {
    if def.gives != Kind::Query {
        return def.gives.clone();
    }
    let query = &params["query"];
    query["_"].as_str().and_then(|name| schema.method(name)).map_or(Kind::Query, |inner| result_of(schema, inner, query))
}

impl App {
    pub fn cfg(&self) -> Rc<Config> {
        self.settings.borrow().clone()
    }

    pub fn use_settings(&self, cfg: Config) {
        crate::log::set(cfg.log_level, cfg.log_bytes, cfg.log_backups, cfg.log_screen);
        self.trust.inside.set(cfg.local_addresses);
        *self.settings.borrow_mut() = Rc::new(cfg);
        self.accounts.borrow().values().for_each(|a| a.use_limits());
    }

    pub fn plan(&self, dc: i32, key: Rc<Key>, salt: i64, greeting: &str, links: usize) -> Plan {
        let greeting = self.schema.method(greeting).map_or(Vec::new(), |d| d.id.to_le_bytes().to_vec());
        Plan { key, dc, salt, hello: self.hello.clone(), greeting, links, bulk: false }
    }

    pub fn add_account(self: &Rc<Self>, saved: Saved, store: Store) -> Option<Rc<Account>> {
        let whole: [u8; 256] = saved.key.try_into().ok()?;
        let key = Rc::new(Key::new(whole));
        let (tx, rx) = mpsc::unbounded_channel();
        let pool = Pool::start(self.plan(saved.dc, key.clone(), 0, "updates.getState", self.cfg().connections), tx.clone());
        let account = Rc::new(Account {
            app: self.clone(),
            id: saved.id,
            token: saved.token.clone(),
            store,
            dc: Cell::new(saved.dc),
            key: RefCell::new(key),
            pool: RefCell::new(Rc::new(pool)),
            peers: RefCell::new(Peers::load(saved.id, saved.peers)),
            inbox: RefCell::new(Inbox::load(&saved.state, saved.channels, saved.updates)),
            files: Files::new(saved.keys),
            gone: RefCell::new(None),
            closed: Cell::new(false),
            events: tx,
            meter: Meter::new(&saved.limits),
            dialogs_at: tokio::sync::Mutex::new(f64::NEG_INFINITY),
            refused_at: Cell::new(0.0),
            refused_last: Cell::new(f64::NEG_INFINITY),
            reminded: Cell::new(f64::NEG_INFINITY),
            resting: Cell::new(None),
            dates_at: Cell::new(util::now() + DATES_EVERY * f64::from(util::random::<1>()[0]) / 256.0),
        });
        account.use_limits();
        account.learn(&json!([saved.me]));
        if let Some(old) = self.accounts.borrow_mut().insert(saved.token, account.clone()) {
            old.close();
        }
        updates::webhook::begin(&account);
        let work = tokio::task::spawn_local(updates::run(account.clone(), rx));
        tokio::task::spawn_local(async move {
            if work.await.is_err() {
                crate::error!("The updates part failed, the program ends so that it is started again");
                crate::log::finish();
                std::process::exit(1);
            }
        });
        Some(account)
    }
}

impl Account {
    pub fn pool(&self) -> Rc<Pool> {
        self.pool.borrow().clone()
    }

    pub fn home(&self) -> i32 {
        self.dc.get()
    }

    pub fn key(&self) -> Rc<Key> {
        self.key.borrow().clone()
    }

    pub fn close(&self) {
        self.closed.set(true);
        self.pool().close();
        self.files.close();
        self.inbox.borrow().wake.notify_waiters();
    }

    pub fn key_lost(self: &Rc<Self>, key: [u8; 8], why: String) {
        if self.closed.get() || self.key.borrow().id != key || self.resting.get() == Some(key) {
            return;
        }
        let now = util::now();
        let first = self.gone.borrow().is_none();
        if first {
            self.refused_at.set(now);
        }
        if first || now - self.reminded.get() > REMIND_EVERY {
            self.reminded.set(now);
            crate::warning!(
                "[{}] Telegram refuses this login ({why}). No requests and updates until it works again, it is tried every {:.0}s. To log in again: bash {}",
                self.id,
                REFUSED_PAUSE.1,
                login_command()
            );
        }
        let rest = if now - self.refused_last.replace(now) > REMIND_EVERY { REFUSED_PAUSE.0 } else { REFUSED_PAUSE.1 };
        *self.gone.borrow_mut() = Some(why);
        self.pool().close();
        self.files.close();
        self.resting.set(Some(key));
        let me = self.clone();
        tokio::task::spawn_local(async move {
            crate::engine::pause(rest).await;
            if me.resting.get() == Some(key) && !me.closed.get() {
                me.resting.set(None);
                me.start_pool(1);
            }
        });
    }

    fn start_pool(&self, links: usize) {
        let plan = self.app.plan(self.dc.get(), self.key.borrow().clone(), 0, "updates.getState", links);
        *self.pool.borrow_mut() = Rc::new(Pool::start(plan, self.events.clone()));
    }

    fn connect(&self) {
        self.resting.set(None);
        self.start_pool(self.app.cfg().connections);
        if self.gone.borrow_mut().take().is_some() {
            self.inbox.borrow_mut().hurry();
        }
    }

    pub fn refusal(&self) -> Option<(f64, String)> {
        let why = self.gone.borrow().clone()?;
        Some((util::now() - self.refused_at.get(), format!("{why}, log in again with /login, the token stays the same")))
    }

    pub fn renew(&self, dc: i32, key: Rc<Key>) {
        let old = self.pool();
        self.dc.set(dc);
        let same = std::mem::replace(&mut *self.key.borrow_mut(), key.clone()).id == key.id;
        self.files.close();
        self.refused_last.set(f64::NEG_INFINITY);
        self.connect();
        let body = self.app.schema.method("auth.logOut").map_or(Vec::new(), |d| d.id.to_le_bytes().to_vec());
        tokio::task::spawn_local(async move {
            if !same {
                let _ = old.ask(body, Way::Once, LIMIT).await;
            }
            old.close();
        });
    }

    pub fn message(&self, message: &Value) -> Option<Value> {
        self.peers.borrow_mut().saw(message);
        convert(message, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub fn scheduled(&self, message: &Value) -> Option<Value> {
        scheduled(message, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub async fn settled(&self, limit: f64) {
        let end = util::now() + limit;
        while self.inbox.borrow_mut().position().0 == 0 && util::now() < end {
            crate::engine::pause(SETTLE_LOOK).await;
        }
    }

    pub fn is_up(&self) {
        if self.resting.get().is_some() {
            return;
        }
        if let Some((time, _)) = self.refusal() {
            crate::notice!("[{}] the login works again after {time:.0}s", self.id);
            self.pool().close();
            self.connect();
        }
    }

    pub fn learn(&self, items: &Value) {
        let news = self.peers.borrow_mut().learn(items);
        self.keep(news);
    }

    fn keep(&self, news: peers::News) -> usize {
        let all: Vec<Change> = news.into_iter().map(|(id, data)| data.map_or(Change::Forget(id), |data| Change::Peer(id, data))).collect();
        let count = all.len();
        if count > 0 {
            self.store.save(Change::Together(all));
        }
        count
    }

    fn note_dates(&self) -> bool {
        let news = self.peers.borrow_mut().dates(self.meter.get(Limit::KnownPeopleDays));
        self.keep(news) < peers::DATES_AT_ONCE
    }

    pub fn look_at_dates(&self) {
        let now = util::now();
        if now >= self.dates_at.get() {
            self.dates_at.set(now + if self.note_dates() { DATES_EVERY } else { DATES_AGAIN });
        }
    }

    pub fn forget_old(&self) {
        let news = self.peers.borrow_mut().forget_old();
        self.keep(news);
    }

    pub fn note_all_dates(&self) {
        while !self.note_dates() {}
    }

    pub fn learn_from(&self, answer: &Value) {
        self.learn(answer);
        self.learn(&answer["users"]);
        self.learn(&answer["chats"]);
    }

    pub async fn call(&self, method: &str, params: &Value) -> Result<Value, ApiError> {
        self.call_within(method, params, LIMIT).await
    }

    pub async fn call_within(&self, method: &str, params: &Value, limit: f64) -> Result<Value, ApiError> {
        if let Some((_, why)) = self.refusal() {
            return Err(ApiError::new(401, format!("Unauthorized: {why}")));
        }
        let (def, body) = self.with_names(|book| self.app.schema.write_method(method, params, book)).await?;
        self.meter.messages(method, params)?;
        let way = self.app.schema.kind_of(&def);
        let ticket = (way != Way::Read).then(|| Ticket::new(self));
        let key = self.key.borrow().id;
        let data = self.pool().ask(body, way, limit).await.inspect_err(|e| self.look_at(key, e))?;
        let kind = result_of(&self.app.schema, &def, params);
        let answer = self.app.schema.read(&kind, &data).map_err(|e| ApiError::new(500, format!("Internal Server Error: {e}")))?;
        self.learn_from(&answer);
        if ticket.is_some() {
            let news = if answer["updates"].is_object() { &answer["updates"] } else { &answer };
            updates::take(self, news.clone(), false, true);
            let place = params.get("channel").or(params.get("peer")).and_then(|c| self.peers.borrow().id_of(c).ok());
            updates::affected(self, place.and_then(peers::channel_id), &answer);
        }
        Ok(answer)
    }

    async fn with_names<T>(&self, work: impl Fn(&Peers) -> Result<T, Trouble>) -> Result<T, ApiError> {
        let mut tried = Vec::new();
        loop {
            let done = work(&self.peers.borrow());
            match done {
                Ok(x) => return Ok(x),
                Err(Trouble::Wrong(text)) => return Err(ApiError::bad(text)),
                Err(Trouble::Unknown(name)) => {
                    if tried.contains(&name) || tried.len() >= NAMES_AT_ONCE {
                        return Err(ApiError::bad("chat not found"));
                    }
                    self.look_for(&name).await?;
                    tried.push(name);
                }
            }
        }
    }

    pub async fn find_chat(&self, chat: &Value) -> Result<(), ApiError> {
        self.with_names(|book| book.find(chat, Side::Peer).map(|_| ())).await
    }

    fn look_at(&self, key: [u8; 8], e: &Failure) {
        if e.login_gone() {
            let _ = self.events.send(Event::KeyLost(key, e.to_string()));
        }
    }

    async fn plain(&self, method: &str, params: Value) -> Result<Value, ApiError> {
        let book = Peers::default();
        let (def, body) = match self.app.schema.write_method(method, &params, &book) {
            Ok(x) => x,
            Err(e) => return Err(ApiError::bad(format!("{e:?}"))),
        };
        let data = self.pool().ask(body, Way::Read, LIMIT).await?;
        let answer = self.app.schema.read(&def.gives, &data).map_err(|e| ApiError::new(500, format!("Internal Server Error: {e}")))?;
        self.learn_from(&answer);
        Ok(answer)
    }

    async fn look_for(&self, name: &str) -> Result<(), ApiError> {
        if name.parse::<i64>().is_err() {
            return match self.plain("contacts.resolveUsername", json!({ "username": name })).await {
                Err(e) if e.code == 400 => Err(ApiError::bad("chat not found")),
                other => other.map(|_| ()),
            };
        }
        self.load_dialogs().await
    }

    pub async fn load_dialogs(&self) -> Result<(), ApiError> {
        let mut loaded_at = self.dialogs_at.lock().await;
        let began = util::now();
        if began - *loaded_at < DIALOGS_PAUSE {
            return Ok(());
        }
        let (mut date, mut id, mut peer) = (0, 0, json!({ "_": "inputPeerEmpty" }));
        for _ in 0..DIALOG_PAGES {
            let page = self.plain("messages.getDialogs", json!({ "offset_date": date, "offset_id": id, "offset_peer": peer, "limit": 100, "hash": 0 })).await?;
            for dialog in page["dialogs"].as_array().into_iter().flatten() {
                if let (Some(channel), Some(pts)) = (dialog["peer"]["channel_id"].as_i64(), dialog["pts"].as_i64()) {
                    self.inbox.borrow_mut().begin_at(channel, pts);
                }
            }
            let count = page["dialogs"].as_array().map_or(0, Vec::len);
            if page["_"] != "messages.dialogsSlice" || count == 0 {
                break;
            }
            let last = &page["dialogs"][count - 1];
            let found = page["messages"].as_array().into_iter().flatten().find(|m| m["peer_id"] == last["peer"] && m["id"] == last["top_message"]);
            let Some(message) = found else { break };
            let next = peers::chat_id_of(&last["peer"]).and_then(|c| {
                self.peers.borrow().find(&Value::from(c), Side::Peer).ok()
            });
            let Some(next) = next else { break };
            (date, id, peer) = (message["date"].as_i64().unwrap_or(0), message["id"].as_i64().unwrap_or(0), next);
        }
        *loaded_at = began;
        Ok(())
    }
}
