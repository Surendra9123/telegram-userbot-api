// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::peers::Peers;
use super::{Account, ApiError, App};
use crate::constants::network::{MOST_PROXIES, PROXY_CHECK_LIMIT, USUAL_PROXY, WRONG_HOME};
use crate::constants::telegram::{FIRST_DC, TEST_SERVERS};
use crate::engine::crypto::Key;
use crate::engine::keys::new_key;
use crate::engine::network::framing::Shape;
use crate::engine::network::proxy::{about, link, name, read, Entry};
use crate::engine::network::talk::probe;
use crate::engine::network::{book, way, Network};
use crate::engine::pool::Pool;
use crate::engine::session::Kind;
use crate::methods::params::Params;
use crate::utils::{self, web::Trust};
use crate::storage::Change;
use serde_json::{json, Map, Value};
use std::rc::Rc;
use tokio::sync::mpsc;

fn is_usual(value: &Value) -> bool {
    value.as_str().is_some_and(|t| t.trim().eq_ignore_ascii_case(USUAL_PROXY))
}

fn entries_in(given: &Value) -> Result<Vec<Entry>, ApiError> {
    let found = read(given).map_err(ApiError::bad)?;
    match found.len() {
        0 => Err(ApiError::bad("proxy is empty")),
        1..=MOST_PROXIES => Ok(found),
        _ => Err(ApiError::bad(format!("at most {MOST_PROXIES} proxies are possible."))),
    }
}

pub fn wanted(own: &Value, params: &Params) -> Result<Value, ApiError> {
    let mut out: Map<String, Value> = own.as_object().cloned().unwrap_or_default();
    if let Some(given) = params.get("proxy") {
        out.remove("proxies");
        if !is_usual(given) {
            out.insert("proxies".into(), entries_in(given)?.iter().map(link).collect());
        }
    }
    if let Some(given) = params.get("transport") {
        out.remove("transport");
        if !is_usual(given) {
            out.insert("transport".into(), Shape::named(given.as_str().unwrap_or("")).map_err(ApiError::bad)?.name().into());
        }
    }
    Ok(if out.is_empty() { Value::Null } else { out.into() })
}

pub async fn check(entries: &[Entry], shape: Shape, trust: &Rc<Trust>, dc: i32) -> Value {
    let one = |entry: &Entry| {
        let (entry, net) = (entry.clone(), Network::new(vec![entry.clone()], shape, trust.clone()));
        tokio::task::spawn_local(async move {
            let mut out = json!({ "proxy": about(&entry), "is_working": false });
            match probe(&net, 0, dc).await {
                Ok(seconds) => (out["is_working"], out["seconds"]) = (true.into(), ((seconds * 1000.0).round() / 1000.0).into()),
                Err(e) => out["error"] = utils::sentence(e.to_string()).into(),
            }
            out
        })
    };
    let mut out = Vec::new();
    for work in entries.iter().map(one).collect::<Vec<_>>() {
        out.extend(work.await.ok());
    }
    out.into()
}

async fn leads_home(app: &Rc<App>, who: String, entry: Entry, like: &Network, home: i32) -> Result<(), String> {
    let net = Network::new(vec![entry], like.shape, like.trust.clone());
    let made = new_key(&who, &net, home).await.map_err(|e| match e.to_string() {
        text if text.ends_with(WRONG_HOME) => format!("it leads to another data center than {}", home % TEST_SERVERS),
        text => format!("no connection to data center {home} can be made ({text})"),
    })?;
    let unclear = |e: String| format!("it does not lead to data center {home} ({e})");
    let (def, body) = app.schema.write_method("help.getConfig", &json!({}), &Peers::default()).map_err(|e| unclear(format!("{e:?}")))?;
    let plan = app.plan(who, net, app.hello(0), home, Rc::new(Key::new(made.key)), made.salt, "help.getNearestDc", 1);
    let pool = Pool::start(plan, mpsc::unbounded_channel().0);
    let answer = pool.ask(body, Kind::Read, PROXY_CHECK_LIMIT).await;
    pool.close();
    let config = app.schema.read(&def.gives, &answer.map_err(|e| unclear(e.to_string()))?).map_err(|e| unclear(e.to_string()))?;
    match config["this_dc"].as_i64() {
        Some(there) if there != i64::from(home % TEST_SERVERS) => Err(format!("it leads to data center {there} instead of {}", home % TEST_SERVERS)),
        _ => Ok(()),
    }
}

impl App {
    pub fn network(&self, own: &Value) -> Rc<Network> {
        if own.is_null() {
            return self.net.borrow().clone();
        }
        let cfg = self.cfg();
        let shape = own["transport"].as_str().and_then(|n| Shape::named(n).ok()).unwrap_or(cfg.shape);
        match read(&own["proxies"]).unwrap_or_default() {
            none if none.is_empty() => {
                let net = Network::new(cfg.entries.clone(), shape, self.owner_trust.clone());
                net.hide(cfg.public);
                net
            }
            entries => Network::new(entries, shape, self.trust.clone()),
        }
    }

    pub fn use_network(&self) {
        let cfg = self.cfg();
        let new = Network::new(cfg.entries.clone(), cfg.shape, self.owner_trust.clone());
        if !new.same(&self.net.borrow()) {
            crate::notice!("[Telegram] The way to Telegram is now {}, transport {}.", new.shown(), new.shape.name());
            *self.net.borrow_mut() = new;
        }
        self.net.borrow().hide(cfg.public);
        self.accounts.borrow().values().for_each(|a| a.use_network());
    }

    pub async fn check_proxy(&self, params: &Params) -> Result<Value, ApiError> {
        let entries = params.get("proxy").map_or_else(|| Ok(self.cfg().entries.clone()), entries_in)?;
        let entries = if entries.is_empty() { vec![None] } else { entries };
        Ok(check(&entries, self.cfg().shape, &self.owner_trust, FIRST_DC).await)
    }
}

impl Account {
    pub fn learn_addresses(self: &Rc<Self>) {
        let test = self.home() > TEST_SERVERS;
        if self.pool().first_up().is_none() || self.gone.borrow().is_some() || !book::is_due(test) {
            return;
        }
        let me = self.clone();
        tokio::task::spawn_local(async move {
            match me.call("help.getConfig", &json!({})).await {
                Ok(config) if book::learn(test, &config) => me.store.save(Change::Addresses(book::on_paper(test))),
                Ok(_) => {}
                Err(e) => crate::info!("[{}] Telegram's addresses cannot be fetched: {}", me.id, e.text),
            }
        });
    }

    pub(super) async fn look_at_way(&self, net: &Rc<Network>) -> Result<Option<usize>, String> {
        let used = net.entry(way::road(self.key().id, net));
        let now = net.entries.iter().position(|entry| entry == used).unwrap_or(0);
        let work = |road: usize| {
            let (app, entry, net, who, home) = (self.app.clone(), net.entries[road].clone(), net.clone(), format!("{} check", self.id), self.home());
            tokio::task::spawn_local(async move { leads_home(&app, who, entry, &net, home).await })
        };
        let failed = |_| Err("it cannot be checked".to_string());
        let Err(e) = work(now).await.unwrap_or_else(failed) else { return Ok(None) };
        let others: Vec<_> = (0..net.entries.len()).filter(|road| *road != now).map(|road| (road, work(road))).collect();
        for (road, check) in others {
            if check.await.unwrap_or_else(failed).is_ok() {
                return Ok(Some(road));
            }
        }
        Err(e)
    }

    pub fn net(&self) -> Rc<Network> {
        self.net.borrow().clone()
    }

    pub fn use_network(&self) {
        let new = self.app.network(&self.own_net.borrow());
        self.net().hide(new.is_hidden());
        if !new.same(&self.net()) {
            crate::info!("[{}] The way to Telegram is now {}, transport {}.", self.id, new.shown(), new.shape.name());
            *self.net.borrow_mut() = new;
            self.reconnect();
        }
    }

    pub fn keep_network(&self, own: Value) {
        *self.own_net.borrow_mut() = own;
        self.save_limits();
    }

    pub fn set_proxy(&self, params: &Params) -> Result<Value, ApiError> {
        if params.get("proxy").or(params.get("transport")).is_none() {
            return Err(ApiError::bad("give proxy, transport or both."));
        }
        let own = wanted(&self.own_net.borrow(), params)?;
        self.keep_network(own);
        self.use_network();
        Ok(true.into())
    }

    pub fn delete_proxy(&self) -> Value {
        self.keep_network(Value::Null);
        self.use_network();
        true.into()
    }

    pub fn show_proxy(&self) -> Value {
        let (net, own) = (self.net(), self.own_net.borrow());
        let is_own = own["proxies"].is_array();
        let shown = if is_own || !self.app.cfg().public { net.entries.iter().map(about).collect() } else { json!([]) };
        let mut out = json!({ "proxies": shown, "transport": net.shape.name(), "is_own": !own.is_null(), "is_connected": self.pool().first_up().is_some() });
        if let Some(road) = way::current(self.key().id, &net).filter(|_| is_own || !self.app.cfg().public) {
            out["current"] = name(net.entry(road)).into();
        }
        out
    }

    pub async fn check_proxy(&self, params: &Params) -> Result<Value, ApiError> {
        let net = self.net();
        let given = params.get("proxy").map(entries_in).transpose()?;
        let trust = if given.is_some() { &self.app.trust } else { &net.trust };
        if given.is_none() && self.own_net.borrow()["proxies"].is_null() && self.app.cfg().public {
            return Err(ApiError::bad("proxy is empty"));
        }
        Ok(check(&given.unwrap_or_else(|| net.entries.clone()), net.shape, trust, self.home()).await)
    }
}
