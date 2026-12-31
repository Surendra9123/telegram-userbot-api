// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::network::wanted;
use super::password::prove;
use super::peers::Peers;
use super::session::Session;
use super::{ApiError, App};
use crate::constants::accounts::{CALL_LIMIT, LOGIN_LETTERS_SHOWN, LOGIN_LIFE, LOGIN_MOVES, LONGEST_WAIT, SETTLE_LIMIT};
use crate::constants::telegram::{FIRST_DC, TEST_SERVERS};
use crate::constants::texts::HOW_TO_LOG_IN;
use crate::engine::crypto::Key;
use crate::engine::keys::{new_key, secret};
use crate::engine::network::Network;
use crate::engine::pool::Pool;
use crate::engine::session::Event;
use crate::engine::{beside, pause, Failure};
use crate::methods::params::Params;
use crate::schema::decode::base64_of;
use crate::schema::encode::from_base64;
use crate::storage::{Change, Saved};
use crate::utils;
use base64::Engine;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use tokio::sync::{mpsc, Notify};

#[derive(Clone)]
enum Step {
    Start,
    Code { hash: String, about: Value },
    Password { hint: String },
    Qr { url: String, expires: f64 },
    Ready { token: String, user: Value },
    Failed(ApiError),
}

pub struct Login {
    id: String,
    name: String,
    app: Rc<App>,
    phone: String,
    bot: Option<String>,
    api: (i32, String),
    hello: Rc<Vec<u8>>,
    own_net: Value,
    net: Rc<Network>,
    used: Cell<f64>,
    dc: Cell<i32>,
    key: RefCell<Option<Rc<Key>>>,
    pool: RefCell<Option<Rc<Pool>>>,
    events: mpsc::UnboundedSender<Event>,
    step: RefCell<Step>,
    news: Notify,
    turn: tokio::sync::Mutex<()>,
    imported: Cell<bool>,
}

fn how_sent(code: &Value) -> Value {
    let short = |v: &Value, start: &str| v["_"].as_str().and_then(|n| n.strip_prefix(start)).map(str::to_lowercase);
    let mut out = json!({ "sent_by": short(&code["type"], "auth.sentCodeType") });
    for (name, from) in [("length", &code["type"]["length"]), ("url", &code["type"]["url"]), ("pattern", &code["type"]["pattern"]), ("resend_after", &code["timeout"])] {
        if !from.is_null() {
            out[name] = from.clone();
        }
    }
    if let Some(next) = short(&code["next_type"], "auth.codeType") {
        out["resend_by"] = next.into();
    }
    out
}

pub async fn handle(app: &Rc<App>, params: &Params) -> Result<Value, ApiError> {
    let Some(id) = params.text("login") else { return begin(app, params).await };
    let found = app.logins.borrow().get(&id).cloned();
    let login = found.ok_or_else(|| ApiError::bad("this login is unknown or has expired; start again."))?;
    login.used.set(utils::now());
    if let Some(code) = params.text("code") {
        let _turn = login.turn.lock().await;
        login.give_code(&code).await.map_err(|e| login.failed(e))?;
    } else if let Some(password) = params.whole_text("password") {
        let _turn = login.turn.lock().await;
        login.give_password(password).await.map_err(|e| login.failed(e))?;
    } else if params.flag("resend") {
        let _turn = login.turn.lock().await;
        login.resend().await.map_err(|e| login.failed(e))?;
    } else {
        login.wait(params.int("timeout").unwrap_or(0) as f64).await;
    }
    login.state()
}

async fn begin(app: &Rc<App>, params: &Params) -> Result<Value, ApiError> {
    let (phone, session, qr) = (params.text("phone_number"), params.text("session"), params.flag("qr"));
    let session = session.map(|s| Session::read(&s)).transpose()?;
    let bot = params.text("bot_token").map(bot_token).transpose()?;
    if let Some(account) = bot.as_ref().and_then(|token| app.accounts.borrow().get(token).cloned()).filter(|a| !a.is_refused()) {
        let user = account.peers.borrow().user(account.id);
        return Ok(json!({ "login": "", "state": "ready", "token": bot, "user": user }));
    }
    if let Some(known) = session.as_ref().and_then(|s| app.with_key(&s.key)) {
        let (user, token) = (known.peers.borrow().user(known.id), known.token.borrow().clone());
        return Ok(json!({ "login": "", "state": "ready", "token": token, "user": user }));
    }
    if phone.is_none() && session.is_none() && bot.is_none() && !qr {
        return Err(ApiError::bad(HOW_TO_LOG_IN));
    }
    let cfg = app.cfg();
    if !cfg.login_key.is_empty() && !utils::same_secret(&params.text("key").unwrap_or_default(), &cfg.login_key) {
        return Err(ApiError::new(403, "Forbidden: logins on this server need the right key."));
    }
    if app.logins.borrow().values().filter(|l| l.is_open()).count() as u64 >= cfg.logins_at_once {
        return Err(ApiError::new(429, "Too Many Requests: too many logins are open; they expire after 10 minutes."));
    }
    app.login_rate.borrow_mut().take(1, cfg.logins_per_hour, 3600.0)?;
    let api = match (params.int("api_id"), params.text("api_hash")) {
        (Some(id), Some(hash)) => (i32::try_from(id).map_err(|_| ApiError::bad("api_id is wrong."))?, hash),
        (None, None) => match session.as_ref().map(|s| s.api_id).filter(|id| *id > 0) {
            Some(id) => (id, String::new()),
            None => (cfg.api_id, cfg.api_hash.clone()),
        },
        _ => return Err(ApiError::bad("api_id and api_hash belong together.")),
    };
    if api.0 == 0 {
        return Err(ApiError::bad("api_id and api_hash are missing; they are free at my.telegram.org."));
    }
    let own_net = wanted(&Value::Null, params)?;
    let (tx, rx) = mpsc::unbounded_channel();
    let digits: String = phone.unwrap_or_default().chars().filter(char::is_ascii_digit).collect();
    let id = utils::secret_name(32);
    let login = Rc::new(Login {
        name: format!("Login {}", &id[..LOGIN_LETTERS_SHOWN]),
        id,
        app: app.clone(),
        phone: digits,
        bot,
        hello: app.hello(api.0),
        net: app.network(&own_net),
        own_net,
        api,
        used: Cell::new(utils::now()),
        dc: Cell::new(if params.flag("test_mode") { TEST_SERVERS + FIRST_DC } else { FIRST_DC }),
        key: RefCell::new(None),
        pool: RefCell::new(None),
        events: tx,
        step: RefCell::new(Step::Start),
        news: Notify::new(),
        turn: tokio::sync::Mutex::new(()),
        imported: Cell::new(false),
    });
    app.logins.borrow_mut().insert(login.id.clone(), login.clone());
    let with = match &session {
        Some(_) => "a session string",
        None if login.bot.is_some() => "a bot token",
        None if qr => "a QR code",
        None => "a phone number",
    };
    crate::info!("[{}] Begins with {with}, api_id {}. Way to Telegram: {}", login.name, login.api.0, login.net.shown());
    tokio::task::spawn_local(expire(login.clone()));
    let done = match session {
        Some(session) => login.import(session).await,
        None if login.bot.is_some() => login.enter_bot().await,
        None if qr => login.show_qr().await,
        None => login.send_code().await,
    };
    if let Err(e) = done {
        login.end();
        return Err(login.failed(e));
    }
    tokio::task::spawn_local(watch(login.clone(), rx));
    login.state()
}

async fn expire(login: Rc<Login>) {
    while utils::now() - login.used.get() < LOGIN_LIFE && login.app.logins.borrow().contains_key(&login.id) {
        pause(5.0).await;
    }
    if login.is_open() && login.app.logins.borrow().contains_key(&login.id) {
        crate::info!("[{}] Has expired because nobody went on with it.", login.name);
    }
    login.end();
}

async fn watch(login: Rc<Login>, mut events: mpsc::UnboundedReceiver<Event>) {
    loop {
        let left = match &*login.step.borrow() {
            Step::Qr { expires, .. } => (expires - utils::wall()).max(1.0),
            _ => return,
        };
        let scanned = tokio::select! {
            event = events.recv() => match event {
                Some(Event::Updates(_, data)) => login.app.schema.read(&crate::schema::Kind::Query, &data).is_ok_and(|u| u.to_string().contains("\"updateLoginToken\"")),
                Some(_) => false,
                None => return,
            },
            _ = pause(left) => true,
        };
        if !login.app.logins.borrow().contains_key(&login.id) {
            return;
        }
        if scanned {
            crate::debug!("[{}] The QR code was scanned or is too old.", login.name);
            let _turn = login.turn.lock().await;
            if let Err(e) = login.show_qr().await {
                login.set(Step::Failed(login.failed(e)));
            }
        }
    }
}

pub async fn proof(about: Value, password: String) -> Result<Value, ApiError> {
    let ours = secret::<256>().map_err(plain)?;
    let id = about["srp_id"].clone();
    let work = tokio::task::spawn_blocking(move || prove(&password, &about["current_algo"], &about["srp_B"], ours));
    let proof = work.await.map_err(|_| ApiError::new(500, "Internal Server Error: the password could not be checked."))?.map_err(ApiError::bad)?;
    Ok(json!({ "_": "inputCheckPasswordSRP", "srp_id": id, "A": base64_of(&proof.ours), "M1": base64_of(&proof.check) }))
}

impl Login {
    pub fn is_open(&self) -> bool {
        !matches!(*self.step.borrow(), Step::Ready { .. } | Step::Failed(_))
    }

    fn end(&self) {
        self.app.logins.borrow_mut().remove(&self.id);
        if let Some(pool) = self.pool.borrow_mut().take() {
            pool.close();
        }
    }

    fn failed(&self, e: ApiError) -> ApiError {
        let raw = if e.raw.is_empty() { String::new() } else { format!(" ({})", e.raw) };
        crate::info!("[{}] {} {}{raw}", self.name, e.code, e.text);
        ApiError { told: true, ..e }
    }

    fn set(&self, step: Step) {
        match &step {
            Step::Code { about, .. } => crate::info!("[{}] Waits for the code, sent by {}.", self.name, about["sent_by"]),
            Step::Password { .. } => crate::info!("[{}] Waits for the password.", self.name),
            Step::Qr { expires, .. } => crate::debug!("[{}] Shows a QR code for {:.0} s.", self.name, expires - utils::wall()),
            _ => {}
        }
        *self.step.borrow_mut() = step;
        self.news.notify_waiters();
    }

    fn state(&self) -> Result<Value, ApiError> {
        let mut out = json!({ "login": self.id });
        let (name, more) = match self.step.borrow().clone() {
            Step::Start => ("start", json!({})),
            Step::Code { about, .. } => ("code", about),
            Step::Password { hint } => ("password", json!({ "hint": hint })),
            Step::Qr { url, expires } => ("qr", json!({ "url": url, "expires": expires as i64 })),
            Step::Ready { token, user } => ("ready", json!({ "token": token, "user": user })),
            Step::Failed(e) => return Err(e),
        };
        out["state"] = name.into();
        if let (Some(out), Value::Object(more)) = (out.as_object_mut(), more) {
            out.extend(more);
        }
        Ok(out)
    }

    async fn wait(&self, limit: f64) {
        let news = self.news.notified();
        if matches!(*self.step.borrow(), Step::Qr { .. }) {
            let _ = tokio::time::timeout(std::time::Duration::from_secs_f64(limit.clamp(0.0, LONGEST_WAIT)), news).await;
        }
    }

    fn connect(&self, dc: i32, key: Rc<Key>, salt: i64) {
        let pool = Pool::start(self.app.plan(self.name.clone(), self.net.clone(), self.hello.clone(), dc, key.clone(), salt, "help.getNearestDc", 1), self.events.clone());
        self.dc.set(dc);
        *self.key.borrow_mut() = Some(key);
        if let Some(old) = self.pool.borrow_mut().replace(Rc::new(pool)) {
            old.close();
        }
    }

    async fn move_to(&self, dc: i32) -> Result<(), Failure> {
        crate::info!("[{}] Goes to data center {dc}.", self.name);
        let made = new_key(&self.name, &self.net, dc).await?;
        self.connect(dc, Rc::new(Key::new(made.key)), made.salt);
        Ok(())
    }

    async fn ask(&self, method: &str, params: Value) -> Result<Value, Failure> {
        let began = utils::now();
        let done = self.carry(method, params).await;
        let took = (utils::now() - began) * 1000.0;
        match &done {
            Ok(_) => crate::debug!("[{}] Telegram answered {method} in {took:.0} ms.", self.name),
            Err(e) => crate::debug!("[{}] {method} failed after {took:.0} ms: {e}", self.name),
        }
        done
    }

    async fn carry(&self, method: &str, params: Value) -> Result<Value, Failure> {
        let schema = &self.app.schema;
        let (def, body) = schema.write_method(method, &params, &Peers::default()).map_err(|e| Failure::refused(&format!("{e:?}")))?;
        for _ in 0..LOGIN_MOVES {
            if self.pool.borrow().is_none() {
                self.move_to(self.dc.get()).await?;
            }
            let Some(pool) = self.pool.borrow().clone() else { break };
            match pool.ask(body.clone(), schema.kind_of(&def), CALL_LIMIT).await {
                Ok(data) => return schema.read(&def.gives, &data).map_err(Failure::down),
                Err(e) => match e.other_dc() {
                    Some(dc) => self.move_to(beside(self.dc.get(), dc)).await?,
                    None => return Err(e),
                },
            }
        }
        Err(Failure::down("Telegram sends this login from one data center to the next"))
    }

    async fn enter_bot(&self) -> Result<(), ApiError> {
        let ask = json!({ "flags": 0, "api_id": self.api.0, "api_hash": self.api.1, "bot_auth_token": self.bot });
        let answer = self.ask("auth.importBotAuthorization", ask).await.map_err(plain)?;
        self.finish(&answer).await
    }

    async fn send_code(&self) -> Result<(), ApiError> {
        let ask = json!({ "phone_number": self.phone, "api_id": self.api.0, "api_hash": self.api.1, "settings": { "_": "codeSettings" } });
        let sent = self.ask("auth.sendCode", ask).await.map_err(plain)?;
        self.sent(sent).await
    }

    async fn resend(&self) -> Result<(), ApiError> {
        let Step::Code { hash, .. } = self.step.borrow().clone() else { return Err(ApiError::bad("this login does not wait for a code.")) };
        let sent = self.ask("auth.resendCode", json!({ "phone_number": self.phone, "phone_code_hash": hash })).await.map_err(plain)?;
        self.sent(sent).await
    }

    async fn sent(&self, code: Value) -> Result<(), ApiError> {
        match (code["_"].as_str().unwrap_or(""), code["type"]["_"].as_str().unwrap_or("")) {
            ("auth.sentCodeSuccess", _) => self.finish(&code["authorization"]).await,
            ("auth.sentCode", "auth.sentCodeTypeSetUpEmailRequired") => {
                Err(ApiError::bad("Telegram wants an e-mail address for this account first; log in once with a Telegram app."))
            }
            ("auth.sentCode", _) => {
                self.set(Step::Code { hash: code["phone_code_hash"].as_str().unwrap_or("").to_string(), about: how_sent(&code) });
                Ok(())
            }
            _ => Err(ApiError::bad("Telegram wants a payment for this login; use qr=true or log in with a Telegram app.")),
        }
    }

    async fn give_code(&self, code: &str) -> Result<(), ApiError> {
        let Step::Code { hash, .. } = self.step.borrow().clone() else { return Err(ApiError::bad("this login does not wait for a code.")) };
        let digits: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        let code = if digits.bytes().all(|c| c.is_ascii_digit()) { digits } else { code.trim().to_string() };
        let answer = self.ask("auth.signIn", json!({ "phone_number": self.phone, "phone_code_hash": hash, "phone_code": code })).await;
        self.answered(answer).await
    }

    async fn answered(&self, answer: Result<Value, Failure>) -> Result<(), ApiError> {
        match answer {
            Err(e) if e.is("SESSION_PASSWORD_NEEDED") => {
                let about = self.ask("account.getPassword", json!({})).await.map_err(plain)?;
                self.set(Step::Password { hint: about["hint"].as_str().unwrap_or("").to_string() });
                Ok(())
            }
            other => self.finish(&other.map_err(plain)?).await,
        }
    }

    async fn give_password(&self, password: String) -> Result<(), ApiError> {
        if !matches!(*self.step.borrow(), Step::Password { .. }) {
            return Err(ApiError::bad("this login does not wait for a password."));
        }
        for again in [true, false] {
            let about = self.ask("account.getPassword", json!({})).await.map_err(plain)?;
            let check = proof(about, password.clone()).await?;
            match self.ask("auth.checkPassword", json!({ "password": check })).await {
                Err(e) if e.is("SRP_ID_INVALID") && again => {}
                other => return self.finish(&other.map_err(plain)?).await,
            }
        }
        Ok(())
    }

    async fn show_qr(&self) -> Result<(), ApiError> {
        let known: Vec<i64> = self.app.accounts.borrow().values().filter(|a| !a.is_refused()).map(|a| a.id).collect();
        let mut answer = self.ask("auth.exportLoginToken", json!({ "api_id": self.api.0, "api_hash": self.api.1, "except_ids": known })).await;
        if let Ok(moved) = &answer {
            if moved["_"] == "auth.loginTokenMigrateTo" {
                let dc = moved["dc_id"].as_i64().unwrap_or(0) as i32;
                let token = moved["token"].clone();
                self.move_to(beside(self.dc.get(), dc)).await.map_err(plain)?;
                answer = self.ask("auth.importLoginToken", json!({ "token": token })).await;
            }
        }
        match answer {
            Ok(a) if a["_"] == "auth.loginToken" => {
                let token = from_base64(a["token"].as_str().unwrap_or("")).unwrap_or_default();
                let url = format!("tg://login?token={}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(token));
                self.set(Step::Qr { url, expires: a["expires"].as_f64().unwrap_or(0.0) });
                Ok(())
            }
            Ok(a) => self.answered(Ok(a["authorization"].clone())).await,
            Err(e) => self.answered(Err(e)).await,
        }
    }

    async fn import(&self, session: Session) -> Result<(), ApiError> {
        self.imported.set(true);
        self.connect(session.dc, Rc::new(Key::new(session.key)), 0);
        let users = self.ask("users.getUsers", json!({ "id": [{ "_": "inputUserSelf" }] })).await.map_err(plain)?;
        self.finish(&json!({ "_": "auth.authorization", "user": users[0] })).await
    }

    async fn finish(&self, answer: &Value) -> Result<(), ApiError> {
        if answer["_"] == "auth.authorizationSignUpRequired" {
            return Err(ApiError::bad("this phone number has no Telegram account."));
        }
        let user = &answer["user"];
        let (Some(id), Some(key)) = (user["id"].as_i64(), self.key.borrow().clone()) else {
            return Err(ApiError::new(500, "Internal Server Error: Telegram did not name the account."));
        };
        let old = self.app.accounts.borrow().values().find(|a| a.id == id).cloned();
        let cfg = self.app.cfg();
        let full = cfg.max_accounts > 0 && self.app.accounts.borrow().len() as u64 >= cfg.max_accounts;
        if old.is_none() && (full || !cfg.new_accounts) {
            if !self.imported.get() {
                let _ = self.ask("auth.logOut", json!({})).await;
            }
            let why = if cfg.new_accounts { "this server is full." } else { "this server takes no new accounts." };
            return Err(ApiError::new(403, format!("Forbidden: {why}")));
        }
        let own = self.bot.clone().or(old.as_ref().map(|a| a.token.borrow().clone()));
        let token = own.unwrap_or_else(|| format!("{id}:{}", utils::secret_name(35)));
        let dc = self.dc.get();
        let limits = if self.own_net.is_null() { Value::Null } else { json!({ "network": self.own_net }) };
        let new = Saved { id, token: token.clone(), dc, api_id: self.api.0, key: key.bytes().to_vec(), me: user.clone(), limits, ..Saved::default() };
        let created = match &old {
            Some(_) => None,
            None => Some(self.app.vault.create(id).map_err(|e| ApiError::new(500, format!("Internal Server Error: the login cannot be saved ({e}).")))?),
        };
        if let Some(store) = old.as_ref().map(|a| &a.store).or(created.as_ref()) {
            store.save(new.login());
            if old.is_none() && !new.limits.is_null() {
                store.save(Change::Limits(new.limits.to_string()));
            }
            store.flush().await;
        }
        if let Some(pool) = self.pool.borrow_mut().take() {
            pool.close();
        }
        if let Some(account) = &old {
            let before = account.token.replace(token.clone());
            if before != token {
                self.app.accounts.borrow_mut().remove(&before);
                self.app.accounts.borrow_mut().insert(token.clone(), account.clone());
            }
            account.learn(&json!([user]));
            if !self.own_net.is_null() {
                account.keep_network(self.own_net.clone());
            }
            account.renew(dc, key, self.api.0);
        } else if let Some(store) = created {
            if let Some(account) = self.app.add_account(new, store) {
                account.settled(SETTLE_LIMIT).await;
            }
        }
        let kind = if user["bot"] == true { "a bot" } else { "a user account" };
        crate::notice!("[{id}] Logged in as {kind} in data center {dc}{}.", if old.is_some() { ", in place of the login before" } else { "" });
        let about = self.app.accounts.borrow().get(&token).map_or(Value::Null, |a| a.peers.borrow().user(id));
        self.set(Step::Ready { token, user: about });
        Ok(())
    }
}

fn bot_token(text: String) -> Result<String, ApiError> {
    let good = text.split_once(':').is_some_and(|(id, secret)| {
        id.parse::<i64>().is_ok_and(|n| n > 0) && secret.len() >= 20 && secret.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    });
    if good { Ok(text) } else { Err(ApiError { raw: "400 ACCESS_TOKEN_INVALID".into(), ..ApiError::bad("the bot token is wrong.") }) }
}

fn plain(e: Failure) -> ApiError {
    let known = [
        ("ACCESS_TOKEN_INVALID", "the bot token is wrong."),
        ("ACCESS_TOKEN_EXPIRED", "the bot token is no longer valid; @BotFather gives a new one."),
        ("PHONE_NUMBER_INVALID", "the phone number is wrong; give it with the country code."),
        ("PHONE_NUMBER_BANNED", "Telegram has banned this phone number."),
        ("PHONE_NUMBER_UNOCCUPIED", "this phone number has no Telegram account."),
        ("PHONE_NUMBER_FLOOD", "too many codes were requested for this phone number; try again later."),
        ("PHONE_CODE_INVALID", "the code is wrong."),
        ("PHONE_CODE_EMPTY", "the code is empty."),
        ("PHONE_CODE_EXPIRED", "the code has expired; start again."),
        ("PASSWORD_HASH_INVALID", "the password is wrong."),
        ("SEND_CODE_UNAVAILABLE", "Telegram has no other way to send the code."),
        ("API_ID_INVALID", "API_ID and API_HASH in data/.env do not belong together."),
        ("AUTH_KEY_UNREGISTERED", "this session is logged out."),
        ("SESSION_REVOKED", "this session was ended by the account's owner."),
        ("USER_DEACTIVATED", "this account was deleted."),
        ("USER_DEACTIVATED_BAN", "Telegram has banned this account."),
    ];
    if let Failure::KeyLost(why) = &e {
        let twice = why.contains("AUTH_KEY_DUPLICATED");
        return ApiError::bad(if twice { "two programs used this session at the same time, so Telegram has ended it; log in again." } else { "Telegram does not know this session. If a proxy is used, it may lead to a wrong data center." });
    }
    let text = known.iter().find(|(name, _)| e.is(name)).map(|k| k.1);
    let e = ApiError::from(e);
    text.map_or(e.clone(), |text| ApiError::bad(text).like(&e))
}
