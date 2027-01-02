// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod limits;
pub mod network;
pub mod password;
pub mod peers;
pub mod session;
pub mod signin;

use crate::accounts::limits::{Meter, Rate};
use crate::config::{Config, Limit};
use crate::constants::accounts::{CALL_LIMIT, DATES_AGAIN, DATES_AT_ONCE, DATES_EVERY, DIALOGS_AT_ONCE, DIALOGS_PAUSE, DIALOG_PAGES, NAMES_AT_ONCE, PAUSES_KEPT, REFUSED_PAUSE, REMIND_EVERY, SETTLE_LOOK, SLOW_ANSWER, UNKNOWN_KEPT};
use crate::constants::methods::BUSINESS_LINKS_KEPT;
use crate::constants::telegram::TEST_SERVERS;
use crate::constants::updates::TIDY_EVERY;
use crate::engine::{beside, Failure};
use crate::engine::crypto::Key;
use crate::engine::network::proxy::name;
use crate::engine::network::{book, way, Network};
use crate::engine::pool::{hello, Plan, Pool};
use crate::engine::session::{Event, Kind as Way};
use crate::files::{self, Files};
use crate::methods::answers::Answers;
use crate::methods::bots::business::{self, Link};
use crate::schema::encode::{Book, Side, Trouble};
use crate::schema::{Def, Kind, Schema};
use crate::shapes::message::{convert, ephemeral, of_business, scheduled};
use crate::storage::{Change, Saved, Store, Vault};
use crate::updates::{self, Inbox, Ticket};
use crate::utils::kept::Kept;
use crate::utils::web::Trust;
use crate::utils::{self, log};
use peers::Peers;
use session::Session;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::mpsc;

pub struct App {
    pub settings: RefCell<Rc<Config>>,
    pub schema: Schema,
    pub vault: Vault,
    pub hellos: RefCell<HashMap<i32, Rc<Vec<u8>>>>,
    pub accounts: RefCell<HashMap<String, Rc<Account>>>,
    pub logins: RefCell<HashMap<String, Rc<signin::Login>>>,
    pub trust: Rc<Trust>,
    pub owner_trust: Rc<Trust>,
    pub net: RefCell<Rc<Network>>,
    pub login_rate: RefCell<Rate>,
    pub disk_is_full: Cell<bool>,
    pub began: f64,
}

pub struct Account {
    pub app: Rc<App>,
    pub id: i64,
    pub is_bot: bool,
    pub token: RefCell<String>,
    api_id: Cell<i32>,
    pub store: Store,
    dc: Cell<i32>,
    key: RefCell<Rc<Key>>,
    pool: RefCell<Rc<Pool>>,
    net: RefCell<Rc<Network>>,
    own_net: RefCell<Value>,
    pub peers: RefCell<Peers>,
    pub inbox: RefCell<Inbox>,
    pub files: Files,
    pub gone: RefCell<Option<Gone>>,
    pub closed: Cell<bool>,
    events: mpsc::UnboundedSender<Event>,
    pub meter: Meter,
    dialogs_at: tokio::sync::Mutex<f64>,
    refused_at: Cell<f64>,
    refused_last: Cell<f64>,
    reminded: Cell<f64>,
    resting: Cell<bool>,
    turn: Cell<u32>,
    dates_at: Cell<f64>,
    tidy_at: Cell<f64>,
    pub links: RefCell<Kept<String, Link>>,
    pub answers: RefCell<Answers>,
    unknown: RefCell<Kept<String, String>>,
    pauses: RefCell<Kept<(String, String), f64>>,
}

#[derive(Clone)]
pub struct Gone {
    why: String,
    of_way: bool,
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub code: u16,
    pub text: String,
    pub wait: u32,
    pub raw: String,
    pub told: bool,
    pub unsure: bool,
    pub barred: bool,
}

impl ApiError {
    pub fn new(code: u16, text: impl Into<String>) -> Self {
        ApiError { code, text: text.into(), wait: 0, raw: String::new(), told: false, unsure: false, barred: false }
    }

    pub fn after(wait: u32, why: &str) -> Self {
        ApiError { wait, ..ApiError::new(429, format!("Too Many Requests: {why}retry after {wait}")) }
    }

    pub fn like(self, other: &ApiError) -> Self {
        ApiError { raw: other.raw.clone(), ..self }
    }

    pub fn bad(text: impl std::fmt::Display) -> Self {
        ApiError::new(400, format!("Bad Request: {text}"))
    }

    pub fn is_unreadable(&self) -> bool {
        self.code == 500 && self.raw.is_empty() && !self.unsure
    }
}

impl From<Failure> for ApiError {
    fn from(e: Failure) -> Self {
        let raw = if let Failure::Refused(code, text) = &e { format!("{code} {text}") } else { String::new() };
        ApiError { raw, unsure: matches!(e, Failure::Unsure), barred: matches!(e, Failure::Barred(..)), ..ApiError::in_words(e) }
    }
}

impl ApiError {
    fn in_words(e: Failure) -> Self {
        let wait = e.wait();
        if wait > 0 {
            return ApiError::after(wait, "");
        }
        match &e {
            Failure::Refused(401, text) => ApiError::new(401, format!("Unauthorized: {text}")),
            Failure::Refused(403, text) => ApiError::new(403, format!("Forbidden: {text}")),
            Failure::Refused(code, text) if *code >= 500 => ApiError::new(500, format!("Internal Server Error: Telegram answered {text}")),
            Failure::Refused(_, text) => ApiError::bad(text),
            Failure::KeyLost(_) => ApiError::new(401, utils::sentence(format!("Unauthorized: {e}"))),
            Failure::Timeout => ApiError::new(504, utils::sentence(format!("Gateway Timeout: {e}"))),
            Failure::Unsure => ApiError::new(500, utils::sentence(format!("Internal Server Error: {e}"))),
            _ => ApiError::new(503, utils::sentence(format!("Service Unavailable: {e}"))),
        }
    }
}

fn login_command() -> String {
    let data = std::env::current_dir().unwrap_or_default();
    data.parent().unwrap_or(&data).join("login").display().to_string()
}

fn found(answer: Result<Value, ApiError>) -> Result<(), ApiError> {
    answer.map(|_| ()).map_err(|e| if e.code == 400 { ApiError::bad("chat not found").like(&e) } else { e })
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
        crate::utils::log::set(cfg.log_level, cfg.log_bytes, cfg.log_backups, cfg.log_screen);
        self.trust.inside.set(cfg.local_addresses);
        *self.settings.borrow_mut() = Rc::new(cfg);
        self.accounts.borrow().values().for_each(|a| a.use_limits());
        self.use_network();
    }

    pub fn hello(&self, api_id: i32) -> Rc<Vec<u8>> {
        let api_id = if api_id == 0 { self.cfg().api_id } else { api_id };
        self.hellos.borrow_mut().entry(api_id).or_insert_with(|| Rc::new(hello(self.schema.layer, api_id))).clone()
    }

    pub fn with_key(&self, key: &[u8; 256]) -> Option<Rc<Account>> {
        let key = Key::new(*key);
        let same = |own: &Key| own.id == key.id && own.bytes() == key.bytes();
        self.accounts.borrow().values().find(|a| !a.is_refused() && same(&a.key.borrow())).cloned()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn plan(&self, who: String, net: Rc<Network>, hello: Rc<Vec<u8>>, dc: i32, key: Rc<Key>, salt: i64, greeting: &str, links: usize) -> Plan {
        let greeting = self.schema.method(greeting).map_or(Vec::new(), |d| d.id.to_le_bytes().to_vec());
        Plan { who: who.into(), key, net, dc, salt, hello, greeting, links, bulk: false, careful: false }
    }

    pub fn add_account(self: &Rc<Self>, saved: Saved, store: Store) -> Option<Rc<Account>> {
        let whole: [u8; 256] = saved.key.try_into().ok()?;
        let key = Rc::new(Key::new(whole));
        let is_bot = saved.me["bot"] == true;
        let (tx, rx) = mpsc::unbounded_channel();
        let own_net = saved.limits["network"].clone();
        book::learn(saved.dc > TEST_SERVERS, &saved.addresses);
        let net = self.network(&own_net);
        let (known, waiting) = (saved.peers.len(), saved.updates.len());
        let plan = self.plan(saved.id.to_string(), net.clone(), self.hello(saved.api_id), saved.dc, key.clone(), 0, "updates.getState", self.cfg().connections);
        let pool = Pool::start(Plan { careful: true, ..plan }, tx.clone());
        let account = Rc::new(Account {
            app: self.clone(),
            id: saved.id,
            is_bot,
            token: RefCell::new(saved.token.clone()),
            api_id: Cell::new(saved.api_id),
            store,
            dc: Cell::new(saved.dc),
            key: RefCell::new(key),
            pool: RefCell::new(Rc::new(pool)),
            net: RefCell::new(net),
            own_net: RefCell::new(own_net),
            peers: RefCell::new(Peers::load(saved.id, is_bot, saved.peers)),
            inbox: RefCell::new(Inbox::load(is_bot, &saved.state, saved.channels, saved.updates, saved.rooms)),
            files: Files::new(saved.keys),
            gone: RefCell::new(None),
            closed: Cell::new(false),
            events: tx,
            meter: Meter::new(&saved.limits),
            dialogs_at: tokio::sync::Mutex::new(f64::NEG_INFINITY),
            refused_at: Cell::new(0.0),
            refused_last: Cell::new(f64::NEG_INFINITY),
            reminded: Cell::new(f64::NEG_INFINITY),
            resting: Cell::new(false),
            turn: Cell::new(0),
            tidy_at: Cell::new(0.0),
            links: RefCell::new(Kept::new(BUSINESS_LINKS_KEPT.0, BUSINESS_LINKS_KEPT.1)),
            answers: RefCell::default(),
            unknown: RefCell::new(Kept::new(UNKNOWN_KEPT.0, UNKNOWN_KEPT.1)),
            pauses: RefCell::new(Kept::new(PAUSES_KEPT.0, PAUSES_KEPT.1)),
            dates_at: Cell::new(utils::now() + DATES_EVERY * f64::from(utils::random::<1>()[0]) / 256.0),
        });
        account.use_limits();
        account.learn(&json!([saved.me]));
        if let Some(old) = self.accounts.borrow_mut().insert(saved.token, account.clone()) {
            old.close();
        }
        let kind = if is_bot { "bot" } else { "user account" };
        let way = account.net().shown();
        crate::info!("[{}] This is a {kind} in data center {}. {known} people and chats are known, {waiting} updates are waiting. Way to Telegram: {way}", account.id, saved.dc);
        updates::webhook::begin(&account);
        let work = tokio::task::spawn_local(updates::run(account.clone(), rx));
        tokio::task::spawn_local(async move {
            if work.await.is_err() {
                crate::error!("The updates part has failed. The program ends so that it is started again.");
                crate::utils::log::finish();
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

    pub fn key_lost(self: &Rc<Self>, key: [u8; 8], why: String, is_sure: bool) {
        if self.closed.get() || self.key.borrow().id != key || self.resting.get() {
            return;
        }
        if is_sure {
            return self.refused(why);
        }
        let net = self.net();
        let road = way::road(key, &net);
        let (way, told) = (name(net.entry(road)), net.told(road));
        self.stop_trying(Gone { why: format!("{why} over {told}, as if it did not know this login; the way is being checked"), of_way: true });
        let (me, turn) = (self.clone(), self.turn.get());
        tokio::task::spawn_local(async move {
            let found = me.look_at_way(&net).await;
            if me.turn.get() != turn || me.closed.get() {
                return;
            }
            match found {
                Ok(None) => {
                    me.resting.set(false);
                    me.refused(why);
                }
                Ok(Some(road)) => {
                    crate::warning!("[{}] The login is used over {} now because Telegram does not know it over {way}.", me.id, name(net.entry(road)));
                    way::lead(key, &net, road);
                    me.connect();
                }
                Err(e) => {
                    let text = format!("this login cannot be used over {way}: {e}");
                    if me.is_time_to_remind() {
                        crate::warning!("[{}] The way to Telegram does not work: {text}. The login itself may be good; it is tried every {:.0} s. Another way can be chosen with setProxy, deleteProxy or PROXY.", me.id, REFUSED_PAUSE.1);
                    }
                    let why = if net.is_hidden() { format!("this login cannot be used over {told}") } else { text };
                    me.stop_trying(Gone { why, of_way: true });
                    me.try_later();
                }
            }
        });
    }

    fn is_time_to_remind(&self) -> bool {
        let now = utils::now();
        let is_time = now - self.reminded.get() > REMIND_EVERY;
        if is_time {
            self.reminded.set(now);
        }
        is_time
    }

    fn stop_trying(&self, gone: Gone) {
        self.pool().close_because(&gone.why);
        self.files.close();
        let first = self.gone.borrow_mut().replace(gone).is_none();
        if first {
            self.refused_at.set(utils::now());
        }
        self.resting.set(true);
        self.turn.set(self.turn.get() + 1);
    }

    fn try_later(self: &Rc<Self>) {
        let now = utils::now();
        let rest = if now - self.refused_last.replace(now) > REMIND_EVERY { REFUSED_PAUSE.0 } else { REFUSED_PAUSE.1 };
        let (me, turn) = (self.clone(), self.turn.get());
        tokio::task::spawn_local(async move {
            crate::engine::pause(rest).await;
            if me.turn.get() == turn && !me.closed.get() {
                crate::debug!("[{}] The login is tried again.", me.id);
                me.resting.set(false);
                me.start_pool(1);
            }
        });
    }

    fn refused(self: &Rc<Self>, why: String) {
        if !self.is_refused() {
            self.reminded.set(f64::NEG_INFINITY);
        }
        if self.is_time_to_remind() {
            crate::warning!(
                "[{}] Telegram refuses this login ({why}). There are no requests and updates until it works again. It is tried every {:.0} s. Run \"bash {}\" to log in again.",
                self.id,
                REFUSED_PAUSE.1,
                login_command()
            );
        }
        self.stop_trying(Gone { why, of_way: false });
        self.try_later();
    }

    pub fn is_refused(&self) -> bool {
        self.gone.borrow().as_ref().is_some_and(|gone| !gone.of_way)
    }

    pub fn trouble(&self) -> Option<Failure> {
        let gone = self.gone.borrow().clone()?;
        Some(if gone.of_way { Failure::down(gone.why) } else { Failure::KeyLost(self.refusal()?.1) })
    }

    fn start_pool(&self, links: usize) {
        crate::debug!("[{}] {links} connections to data center {} begin.", self.id, self.dc.get());
        let plan = self.app.plan(self.id.to_string(), self.net(), self.hello(), self.dc.get(), self.key.borrow().clone(), 0, "updates.getState", links);
        *self.pool.borrow_mut() = Rc::new(Pool::start(Plan { careful: true, ..plan }, self.events.clone()));
    }

    fn connect(&self) {
        self.resting.set(false);
        self.turn.set(self.turn.get() + 1);
        self.start_pool(self.app.cfg().connections);
        if self.gone.borrow_mut().take().is_some() {
            self.inbox.borrow_mut().hurry();
        }
    }

    pub fn reconnect(&self) {
        if !self.closed.get() {
            crate::info!("[{}] All connections are made anew.", self.id);
            if self.gone.borrow().is_some() {
                self.refused_last.set(f64::NEG_INFINITY);
                self.reminded.set(f64::NEG_INFINITY);
            }
            self.pool().close();
            self.files.close();
            self.connect();
            self.inbox.borrow_mut().hurry();
        }
    }

    pub fn refusal(&self) -> Option<(f64, String)> {
        let Gone { why, of_way } = self.gone.borrow().clone()?;
        let text = if of_way { why } else { format!("Telegram refuses the login of this account: {why}. Log in again with /login; the token stays the same.") };
        Some((utils::now() - self.refused_at.get(), text))
    }

    pub fn hello(&self) -> Rc<Vec<u8>> {
        self.app.hello(self.api_id.get())
    }

    pub fn session(&self) -> Session {
        let api_id = if self.api_id.get() == 0 { self.app.cfg().api_id } else { self.api_id.get() };
        Session { dc: self.dc.get(), api_id, key: self.key.borrow().bytes(), user: self.id, is_bot: self.is_bot }
    }

    pub fn renew(&self, dc: i32, key: Rc<Key>, api_id: i32) {
        let old = self.pool();
        self.dc.set(dc);
        self.api_id.set(api_id);
        let same = std::mem::replace(&mut *self.key.borrow_mut(), key.clone()).id == key.id;
        self.files.close();
        self.refused_last.set(f64::NEG_INFINITY);
        *self.net.borrow_mut() = self.app.network(&self.own_net.borrow());
        self.connect();
        let id = self.id;
        let body = self.app.schema.method("auth.logOut").map_or(Vec::new(), |d| d.id.to_le_bytes().to_vec());
        tokio::task::spawn_local(async move {
            if !same {
                if let Err(e) = old.ask(body, Way::Once, CALL_LIMIT).await {
                    crate::info!("[{id}] The login before could not be ended at Telegram: {e}");
                }
            }
            old.close();
        });
    }

    pub fn message(&self, message: &Value) -> Option<Value> {
        self.peers.borrow_mut().saw(message);
        convert(message, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub fn of_business(&self, update: &Value) -> Option<Value> {
        of_business(update, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub fn ephemeral(&self, message: &Value) -> Option<Value> {
        ephemeral(message, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub fn scheduled(&self, message: &Value) -> Option<Value> {
        scheduled(message, &self.peers.borrow(), &mut self.inbox.borrow_mut().recent)
    }

    pub async fn settled(&self, limit: f64) {
        let end = utils::now() + limit;
        while self.inbox.borrow_mut().position().0 == 0 && utils::now() < end {
            crate::engine::pause(SETTLE_LOOK).await;
        }
    }

    pub fn is_up(&self) {
        if self.resting.get() {
            return;
        }
        if let Some((time, _)) = self.refusal() {
            crate::notice!("[{}] The login works again after {time:.0} s.", self.id);
            self.pool().close();
            self.connect();
        }
    }

    pub fn learn(&self, items: &Value) {
        let news = self.peers.borrow_mut().learn(items);
        self.keep(news);
    }

    pub fn learn_rights(&self, update: &Value) {
        let news = self.peers.borrow_mut().learn_rights(update);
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
        self.keep(news) < DATES_AT_ONCE
    }

    pub fn look_at_dates(&self) {
        let now = utils::now();
        if now >= self.dates_at.get() {
            self.dates_at.set(now + if self.note_dates() { DATES_EVERY } else { DATES_AGAIN });
        }
    }

    pub fn forget_old(&self) {
        let news = self.peers.borrow_mut().forget_old();
        let count = self.keep(news);
        if count > 0 {
            crate::info!("[{}] {count} people and chats without news for a long time were forgotten.", self.id);
        }
    }

    pub fn note_all_dates(&self) {
        while !self.note_dates() {}
    }

    pub fn learn_from(&self, answer: &Value) {
        self.learn(answer);
        self.learn(&answer["users"]);
        self.learn(&answer["chats"]);
    }

    pub fn itself(&self) -> Option<Rc<Account>> {
        self.app.accounts.borrow().values().find(|a| std::ptr::eq(&***a, self)).cloned()
    }

    pub async fn call(&self, method: &str, params: &Value) -> Result<Value, ApiError> {
        self.call_within(method, params, CALL_LIMIT).await
    }

    pub async fn call_within(&self, method: &str, params: &Value, limit: f64) -> Result<Value, ApiError> {
        let began = utils::now();
        let done = self.carry(method, params, limit).await;
        self.note_call(method, began, done.as_ref().err());
        done
    }

    fn note_call(&self, method: &str, began: f64, failed: Option<&ApiError>) {
        let took = utils::now() - began;
        match failed {
            None => crate::log_at!(if took > SLOW_ANSWER { log::INFO } else { log::DEBUG }, "[{}] Telegram answered {method} in {:.0} ms.", self.id, took * 1000.0),
            Some(e) if e.wait > 0 && !e.raw.is_empty() => crate::info!("[{}] Telegram wants a pause of {} s after {method} ({}).", self.id, e.wait, e.raw),
            Some(e) => crate::debug!("[{}] {method} failed after {:.0} ms: {}", self.id, took * 1000.0, if e.raw.is_empty() { &e.text } else { &e.raw }),
        }
    }

    async fn carry(&self, method: &str, params: &Value, limit: f64) -> Result<Value, ApiError> {
        if let Some(e) = self.trouble() {
            return Err(e.into());
        }
        let (def, body) = self.with_names(|book| self.app.schema.write_method(method, params, book)).await?;
        self.meter.messages(method, params)?;
        let way = self.app.schema.kind_of(&def);
        if way == Way::Read {
            self.pause_over(method, params)?;
        }
        let ticket = (way != Way::Read).then(|| Ticket::new(self));
        let key = self.key.borrow().id;
        let link = business::current(method);
        let whole = link.iter().map(|l| (l.dc, business::wrapped(&l.id, &body))).next();
        let elsewhere = whole.as_ref().filter(|(dc, _)| beside(self.home(), *dc) != self.home()).and_then(|_| self.itself());
        let data = match (whole, elsewhere) {
            (Some((dc, body)), Some(me)) => Box::pin(files::through(&me, dc, Rc::new(body))).await?,
            (whole, _) => self.pool().ask(whole.map_or(body, |w| w.1), way, limit).await.inspect_err(|e| {
                self.look_at(key, e);
                self.note_pause(method, params, e);
            })?,
        };
        let kind = result_of(&self.app.schema, &def, params);
        let answer = self.app.schema.read_readable(&kind, &data).map_err(|e| ApiError::new(500, format!("Internal Server Error: {e}.")))?;
        self.learn_from(&answer);
        if answer["full_chat"]["call"].is_object() {
            updates::kinds::note_room_in(self, &answer["full_chat"]);
        }
        if ticket.is_some() && link.is_none() {
            let news = if answer["updates"].is_object() { &answer["updates"] } else { &answer };
            updates::take(self, news.clone(), false, true);
            let place = params.get("channel").or(params.get("peer")).and_then(|c| self.peers.borrow().id_of(c).ok());
            updates::affected(self, place.and_then(peers::channel_id), &answer);
        }
        Ok(answer)
    }

    fn pause_over(&self, method: &str, params: &Value) -> Result<(), ApiError> {
        let until = self.pauses.borrow().get(&(method.to_string(), whom(params))).copied().unwrap_or(0.0);
        let left = (until - utils::now()).ceil();
        if left < 1.0 {
            return Ok(());
        }
        crate::debug!("[{}] Telegram wants {left:.0} s more without {method}. It is not asked.", self.id);
        Err(Failure::Refused(420, format!("FLOOD_WAIT_{left:.0}")).into())
    }

    pub fn try_anyway(&self, method: &str, params: &Value) {
        self.pauses.borrow_mut().remove(&(method.to_string(), whom(params)));
    }

    fn note_pause(&self, method: &str, params: &Value, e: &Failure) {
        if matches!(e, Failure::Refused(_, text) if text.starts_with("FLOOD_WAIT_")) {
            self.pauses.borrow_mut().put((method.to_string(), whom(params)), utils::now() + f64::from(e.wait()));
        }
    }

    pub fn counts(&self) -> Vec<(&'static str, usize)> {
        let (people, chats) = self.peers.borrow().count();
        let own = [("people", people), ("chats", chats), ("answers", self.answers.borrow().count()), ("business connections", self.links.borrow().len())];
        own.into_iter().chain(self.inbox.borrow().counts()).collect()
    }

    pub fn tidy(&self) {
        let now = utils::now();
        if now < self.tidy_at.get() {
            return;
        }
        self.tidy_at.set(now + TIDY_EVERY);
        let mut inbox = self.inbox.borrow_mut();
        inbox.memory.tidy();
        inbox.recent.tidy();
        drop(inbox);
        self.answers.borrow_mut().tidy();
        self.unknown.borrow_mut().tidy();
        self.pauses.borrow_mut().tidy();
        self.links.borrow_mut().tidy();
    }

    pub async fn with_names<T>(&self, work: impl Fn(&Peers) -> Result<T, Trouble>) -> Result<T, ApiError> {
        let mut tried = Vec::new();
        loop {
            let done = work(&self.peers.borrow());
            match done {
                Ok(x) => return Ok(x),
                Err(Trouble::Wrong(text)) => return Err(ApiError::bad(text)),
                Err(Trouble::Unknown(name)) => {
                    if tried.contains(&name) || tried.len() >= NAMES_AT_ONCE {
                        if self.is_bot {
                            self.unknown.borrow_mut().put(name.to_lowercase(), String::new());
                        }
                        return Err(ApiError::bad("chat not found"));
                    }
                    self.look_for(&name).await?;
                    tried.push(name);
                }
            }
        }
    }

    pub async fn find_chat(&self, chat: &Value) -> Result<(), ApiError> {
        if chat.is_null() {
            return Ok(());
        }
        self.with_names(|book| book.find(chat, Side::Peer).map(|_| ())).await
    }

    fn look_at(&self, key: [u8; 8], e: &Failure) {
        if e.login_gone() {
            let _ = self.events.send(Event::KeyLost(key, e.to_string(), true));
        }
    }

    async fn plain(&self, method: &str, params: Value) -> Result<Value, ApiError> {
        let began = utils::now();
        let done = self.ask_plainly(method, params).await;
        self.note_call(method, began, done.as_ref().err());
        done
    }

    async fn ask_plainly(&self, method: &str, params: Value) -> Result<Value, ApiError> {
        let book = Peers::default();
        let (def, body) = match self.app.schema.write_method(method, &params, &book) {
            Ok(x) => x,
            Err(e) => return Err(ApiError::bad(format!("{e:?}"))),
        };
        self.pause_over(method, &params)?;
        let data = self.pool().ask(body, Way::Read, CALL_LIMIT).await.inspect_err(|e| self.note_pause(method, &params, e))?;
        let answer = self.app.schema.read_readable(&def.gives, &data).map_err(|e| ApiError::new(500, format!("Internal Server Error: {e}.")))?;
        self.learn_from(&answer);
        Ok(answer)
    }

    async fn look_for(&self, name: &str) -> Result<(), ApiError> {
        let key = name.to_lowercase();
        if let Some(raw) = self.unknown.borrow().get(&key) {
            return Err(ApiError { raw: raw.clone(), ..ApiError::bad("chat not found") });
        }
        let done = match name.parse() {
            Ok(id) if self.is_bot => self.look_up(id).await,
            Ok(_) => return self.load_dialogs().await,
            Err(_) => found(self.plain("contacts.resolveUsername", json!({ "username": name })).await),
        };
        if let Some(e) = done.as_ref().err().filter(|e| e.code == 400) {
            self.unknown.borrow_mut().put(key, e.raw.clone());
        }
        done
    }

    pub async fn look_up(&self, id: i64) -> Result<(), ApiError> {
        let (method, one) = match peers::channel_id(id) {
            Some(channel) => ("channels.getChannels", json!({ "_": "inputChannel", "channel_id": channel, "access_hash": 0 })),
            None if id < 0 => ("messages.getChats", json!(-id)),
            None => ("users.getUsers", json!({ "_": "inputUser", "user_id": id, "access_hash": 0 })),
        };
        found(self.plain(method, json!({ "id": [one] })).await)
    }

    pub async fn load_dialogs(&self) -> Result<(), ApiError> {
        if self.is_bot {
            return Ok(());
        }
        let mut loaded_at = self.dialogs_at.lock().await;
        let began = utils::now();
        if began - *loaded_at < DIALOGS_PAUSE {
            return Ok(());
        }
        let mut ask = Some(first_dialogs(None));
        for _ in 0..DIALOG_PAGES {
            let Some(now) = ask else { break };
            let (page, next) = self.dialogs(now).await?;
            for dialog in page["dialogs"].as_array().into_iter().flatten() {
                if let (Some(channel), Some(pts)) = (dialog["peer"]["channel_id"].as_i64(), dialog["pts"].as_i64()) {
                    self.inbox.borrow_mut().begin_at(channel, pts);
                }
            }
            ask = next;
        }
        *loaded_at = began;
        Ok(())
    }

    pub async fn dialogs(&self, ask: Value) -> Result<(Value, Option<Value>), ApiError> {
        let page = self.plain("messages.getDialogs", ask.clone()).await?;
        let next = self.dialogs_after(ask, &page);
        Ok((page, next))
    }

    fn dialogs_after(&self, mut ask: Value, page: &Value) -> Option<Value> {
        let dialogs = page["dialogs"].as_array().filter(|_| page["_"] == "messages.dialogsSlice")?;
        let (date, id, chat) = dialogs.iter().rev().find_map(|dialog| place_of(page, dialog))?;
        ask["offset_peer"] = self.peers.borrow().find(&chat.into(), Side::Peer).ok()?;
        (ask["offset_date"], ask["offset_id"]) = (date.into(), id.into());
        Some(ask)
    }
}

fn whom(params: &Value) -> String {
    ["peer", "channel", "chat_id", "user_id"].iter().find_map(|name| params.get(name)).map_or(String::new(), Value::to_string)
}

pub fn last_message<'a>(page: &'a Value, dialog: &Value) -> Option<&'a Value> {
    page["messages"].as_array()?.iter().find(|m| m["peer_id"] == dialog["peer"] && m["id"] == dialog["top_message"])
}

pub fn place_of(page: &Value, dialog: &Value) -> Option<(i64, i64, i64)> {
    let message = last_message(page, dialog).filter(|_| dialog["pinned"] != true)?;
    Some((message["date"].as_i64()?, message["id"].as_i64()?, peers::chat_id_of(&dialog["peer"])?))
}

pub fn first_dialogs(folder: Option<i64>) -> Value {
    json!({ "folder_id": folder, "offset_date": 0, "offset_id": 0, "offset_peer": { "_": "inputPeerEmpty" }, "limit": DIALOGS_AT_ONCE, "hash": 0 })
}
