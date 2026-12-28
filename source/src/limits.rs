// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::config::{limit_names, limit_range, Limit, Limits};
use crate::files::source::Room;
use crate::store::Change;
use crate::util;
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Rate {
    left: f64,
    at: f64,
}

impl Default for Rate {
    fn default() -> Self {
        Rate { left: f64::INFINITY, at: util::now() }
    }
}

impl Rate {
    pub fn take(&mut self, count: u64, most: u64, seconds: f64) -> Result<(), ApiError> {
        if most == 0 || count == 0 {
            return Ok(());
        }
        let (now, all, wanted) = (util::now(), most as f64, count.min(most) as f64);
        self.left = (self.left + (now - self.at) * all / seconds).min(all);
        self.at = now;
        if self.left < wanted {
            let wait = ((wanted - self.left) * seconds / all).ceil().max(1.0) as u32;
            return Err(ApiError { code: 429, text: format!("Too Many Requests: retry after {wait}"), wait });
        }
        self.left -= count as f64;
        Ok(())
    }
}

#[derive(Default)]
pub struct Meter {
    limits: Cell<Limits>,
    own: RefCell<Map<String, Value>>,
    pub blocked: Cell<bool>,
    requests: RefCell<Rate>,
    messages: RefCell<Rate>,
    busy: Cell<u64>,
    pub count: Cell<u64>,
    pub used_at: Cell<i64>,
}

pub struct Pass(Rc<Account>);

impl Drop for Pass {
    fn drop(&mut self) {
        self.0.meter.busy.set(self.0.meter.busy.get() - 1);
    }
}

fn sent_by(method: &str, params: &Value) -> u64 {
    let length = |name: &str| params[name].as_array().map_or(1, Vec::len) as u64;
    match method {
        "messages.sendMessage" | "messages.sendMedia" | "messages.sendInlineBotResult" | "messages.startBot" => 1,
        "messages.sendMultiMedia" => length("multi_media"),
        "messages.forwardMessages" | "messages.sendScheduledMessages" | "messages.sendQuickReplyMessages" => length("id"),
        _ => params["query"]["_"].as_str().map_or(0, |inner| sent_by(inner, &params["query"])),
    }
}

impl Meter {
    pub fn new(saved: &Value) -> Self {
        let own = saved["limits"].as_object().cloned().unwrap_or_default();
        Meter { own: RefCell::new(own), blocked: Cell::new(saved["blocked"] == true), ..Meter::default() }
    }

    pub fn get(&self, what: Limit) -> u64 {
        self.limits.get()[what as usize]
    }

    pub fn bytes(&self, what: Limit) -> u64 {
        self.get(what) << 20
    }

    pub fn messages(&self, method: &str, params: &Value) -> Result<(), ApiError> {
        self.messages.borrow_mut().take(sent_by(method, params), self.get(Limit::MessagesPerMinute), 60.0)
    }

    pub fn own(&self) -> Value {
        Value::Object(self.own.borrow().clone())
    }

    fn all(&self) -> Value {
        Value::Object(limit_names().zip(self.limits.get()).map(|(name, n)| (name, n.into())).collect())
    }
}

impl Account {
    pub fn enter(self: &Rc<Self>) -> Result<Pass, ApiError> {
        let meter = &self.meter;
        if meter.blocked.get() {
            return Err(ApiError::new(403, "Forbidden: this account was blocked by the administrator of this server"));
        }
        meter.requests.borrow_mut().take(1, meter.get(Limit::RequestsPerSecond), 1.0)?;
        let most = meter.get(Limit::RequestsAtOnce);
        if most > 0 && meter.busy.get() >= most {
            return Err(ApiError { code: 429, text: "Too Many Requests: too many requests at the same time, retry after 1".into(), wait: 1 });
        }
        meter.busy.set(meter.busy.get() + 1);
        meter.count.set(meter.count.get() + 1);
        meter.used_at.set(util::wall() as i64);
        Ok(Pass(self.clone()))
    }

    pub fn room(&self) -> Room {
        let cfg = self.app.cfg();
        Room { texts: if cfg.public { 1 << 20 } else { 4 << 20 }, file: self.meter.bytes(Limit::UploadMb), free_disk: Some(cfg.min_free_disk) }
    }

    pub fn use_limits(&self) {
        let mut limits = self.app.cfg().limits;
        for (place, name) in limits.iter_mut().zip(limit_names()) {
            if let Some(own) = self.meter.own.borrow().get(&name).and_then(Value::as_u64) {
                *place = own;
            }
        }
        self.meter.limits.set(limits);
        self.inbox.borrow_mut().room(limits[Limit::Updates as usize], limits[Limit::UpdatesMb as usize] << 20, limits[Limit::UpdatesHours as usize] * 3600);
        self.peers.borrow_mut().most = limits[Limit::KnownPeople as usize] as usize;
    }

    fn save_limits(&self) {
        let about = json!({ "limits": self.meter.own(), "blocked": self.meter.blocked.get() });
        self.store.save(Change::Limits(about.to_string()));
    }

    pub fn block(&self, on: bool) {
        self.meter.blocked.set(on);
        self.save_limits();
        self.inbox.borrow().wake.notify_waiters();
    }

    pub fn set_limits(&self, given: &Map<String, Value>) -> Result<(), ApiError> {
        let names: Vec<String> = limit_names().collect();
        let mut own = self.meter.own.borrow().clone();
        for (name, value) in given {
            let place = names.iter().position(|n| n == name).ok_or_else(|| ApiError::bad(format!("unknown limit {name}, there are {}", names.join(", "))))?;
            if value.is_null() || value == "default" {
                own.remove(name);
                continue;
            }
            let (least, most) = limit_range(place);
            let number = value.as_u64().or_else(|| value.as_str()?.trim().parse().ok()).filter(|n| (least..=most).contains(n));
            own.insert(name.clone(), number.ok_or_else(|| ApiError::bad(format!("{name} must be a number from {least} to {most}, or default")))?.into());
        }
        *self.meter.own.borrow_mut() = own;
        self.use_limits();
        self.save_limits();
        Ok(())
    }

    pub fn show_limits(&self) -> Value {
        let (inbox, (people, chats)) = (self.inbox.borrow(), self.peers.borrow().count());
        let used = json!({
            "updates": inbox.waiting(), "updates_bytes": inbox.bytes(), "requests_at_once": self.meter.busy.get(),
            "known_people": people, "known_chats": chats, "disk_bytes": self.app.vault.size(self.id),
        });
        json!({ "limits": self.meter.all(), "used": used })
    }
}
