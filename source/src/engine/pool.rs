// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::clock::Clock;
use super::crypto::Key;
use super::network::proxy::Entry;
use super::network::Network;
use super::session::{Event, Kind, Session, Setup};
use super::{put_bytes, Answer, Failure};
use crate::constants::engine::{ASK_NEXT_AFTER, HOPE_FOR, POOL_LOOK_AGAIN, SILENT_AFTER};
use crate::constants::network::NO_CONNECTION;
use crate::constants::telegram::{CLIENT_PROXY, INIT_CONNECTION, INIT_FLAGS_AT, INVOKE_WITH_LAYER};
use crate::utils;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use tokio::sync::{mpsc, Notify};

pub struct Pool {
    sessions: Vec<Rc<Session>>,
    ready: Rc<Notify>,
    why: RefCell<Option<String>>,
}

pub fn hello(layer: i32, api_id: i32) -> Vec<u8> {
    let mut b = Vec::with_capacity(96);
    b.extend_from_slice(&INVOKE_WITH_LAYER.to_le_bytes());
    b.extend_from_slice(&layer.to_le_bytes());
    b.extend_from_slice(&INIT_CONNECTION.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&api_id.to_le_bytes());
    for text in ["Userbot API", "Linux", env!("CARGO_PKG_VERSION"), "en", "", "en"] {
        put_bytes(&mut b, text.as_bytes());
    }
    b
}

pub fn hello_through(hello: &Rc<Vec<u8>>, entry: &Entry) -> Rc<Vec<u8>> {
    let Some(proxy) = entry.as_ref().filter(|p| p.is_whole_road()) else { return hello.clone() };
    let mut out = hello.to_vec();
    out[INIT_FLAGS_AT] |= 1;
    out.extend_from_slice(&CLIENT_PROXY.to_le_bytes());
    put_bytes(&mut out, proxy.host.as_bytes());
    out.extend_from_slice(&(proxy.port as u32).to_le_bytes());
    Rc::new(out)
}

pub struct Plan {
    pub who: Rc<str>,
    pub key: Rc<Key>,
    pub net: Rc<Network>,
    pub dc: i32,
    pub salt: i64,
    pub hello: Rc<Vec<u8>>,
    pub greeting: Vec<u8>,
    pub links: usize,
    pub bulk: bool,
    pub careful: bool,
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.close();
    }
}

impl Pool {
    pub fn start(plan: Plan, events: mpsc::UnboundedSender<Event>) -> Self {
        let ready = Rc::new(Notify::new());
        let clock = Rc::new(RefCell::new(Clock::new(plan.salt)));
        let greeting = Rc::new(plan.greeting);
        let sessions = (0..plan.links)
            .map(|i| {
                let setup = Setup {
                    who: format!("[{}] {}onnection {}", plan.who, if plan.bulk { "File c" } else { "C" }, i + 1),
                    key: plan.key.clone(),
                    net: plan.net.clone(),
                    dc: plan.dc,
                    hello: plan.hello.clone(),
                    greeting: greeting.clone(),
                    clock: clock.clone(),
                    phase: i as f64 / plan.links as f64,
                    index: i,
                    bulk: plan.bulk,
                    careful: plan.careful,
                };
                Session::start(setup, events.clone(), ready.clone())
            })
            .collect();
        Pool { sessions, ready, why: RefCell::default() }
    }

    pub fn close(&self) {
        self.sessions.iter().for_each(|s| s.close());
    }

    pub fn close_because(&self, why: &str) {
        *self.why.borrow_mut() = Some(why.to_string());
        self.close();
    }

    pub fn load(&self) -> usize {
        self.sessions.iter().map(|s| s.load()).sum()
    }

    pub fn first_up(&self) -> Option<usize> {
        self.sessions.iter().position(|s| s.up().is_some())
    }

    fn best(&self, kind: Kind, but: Option<&Rc<Session>>) -> Option<Rc<Session>> {
        let now = utils::now();
        let others = || self.sessions.iter().filter(|s| but.is_none_or(|b| !Rc::ptr_eq(b, s)));
        let good = others().filter_map(|s| s.up().map(|(rtt, heard)| (now - heard > SILENT_AFTER, rtt, s)));
        good.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|x| x.2).or_else(|| others().find(|s| s.takes_early(kind))).cloned()
    }

    fn idlest(&self) -> Option<Rc<Session>> {
        let up = self.sessions.iter().filter(|s| s.up().is_some()).min_by_key(|s| s.load());
        up.or_else(|| self.sessions.iter().filter(|s| s.connecting()).min_by_key(|s| s.load())).cloned()
    }

    fn is_hopeless(&self) -> bool {
        self.sessions.iter().all(|s| s.hopeless.get()) && self.first_up().is_none()
    }

    async fn connected(&self, began: f64, end: f64, pick: impl Fn() -> Option<Rc<Session>>) -> Result<Rc<Session>, Failure> {
        loop {
            let is_hopeless = self.is_hopeless();
            if let Some(session) = pick().filter(|_| !is_hopeless) {
                return Ok(session);
            }
            if let Some(why) = self.sessions.iter().find_map(|s| s.lost.borrow().clone()) {
                return Err(Failure::KeyLost(why));
            }
            if self.sessions.iter().all(|s| s.is_closed()) {
                return Err(Failure::down(self.why.borrow().as_deref().unwrap_or("the connection was closed")));
            }
            self.sessions.iter().for_each(|s| s.hurry());
            let now = utils::now();
            if now > end || is_hopeless && (now > began + HOPE_FOR || !self.sessions.iter().any(|s| s.connecting())) {
                return Err(self.out_of_reach());
            }
            let _ = tokio::time::timeout(Duration::from_secs_f64(POOL_LOOK_AGAIN), self.ready.notified()).await;
        }
    }

    fn out_of_reach(&self) -> Failure {
        let why = self.sessions.iter().find_map(|s| s.trouble.borrow().clone());
        why.unwrap_or_else(|| Failure::down(NO_CONNECTION))
    }

    fn late(&self) -> Failure {
        if self.first_up().is_some() { Failure::Timeout } else { self.out_of_reach() }
    }

    pub async fn ask(&self, body: Vec<u8>, kind: Kind, limit: f64) -> Answer {
        let began = utils::now();
        let end = began + limit;
        let body = Rc::new(body);
        loop {
            let session = self.connected(began, end, || self.best(kind, None)).await?;
            let left = |now: f64| Duration::from_secs_f64((end - now).max(0.0));
            let mut first = session.ask(body.clone(), kind);
            if kind != Kind::Read {
                return match tokio::time::timeout(left(utils::now()), first).await {
                    Ok(Ok(answer)) => answer,
                    _ => Err(Failure::Unsure),
                };
            }
            let answer = match tokio::time::timeout(Duration::from_secs_f64(ASK_NEXT_AFTER.min(limit)), &mut first).await {
                Ok(answer) => answer,
                Err(_) => match self.best(kind, Some(&session)) {
                    None => tokio::time::timeout(left(utils::now()), first).await.unwrap_or(Ok(Err(Failure::Timeout))),
                    Some(other) => {
                        crate::debug!("{} has not answered for {ASK_NEXT_AFTER} s; the request goes over connection {} too.", session.name(), other.number());
                        let second = other.ask(body.clone(), kind);
                        let either = async {
                            tokio::select! {
                                a = first => a,
                                a = second => a,
                            }
                        };
                        tokio::time::timeout(left(utils::now()), either).await.unwrap_or(Ok(Err(Failure::Timeout)))
                    }
                },
            };
            match answer {
                Ok(Ok(data)) => return Ok(data),
                Ok(Err(e @ (Failure::Refused(..) | Failure::KeyLost(_)))) => return Err(e),
                Ok(Err(Failure::Timeout)) => return Err(self.late()),
                _ if utils::now() > end => return Err(self.late()),
                _ => super::pause(POOL_LOOK_AGAIN).await,
            }
        }
    }

    pub async fn carry(&self, body: Rc<Vec<u8>>, limit: f64) -> Answer {
        let began = utils::now();
        let end = began + limit;
        loop {
            let session = self.connected(began, end, || self.idlest()).await?;
            let left = Duration::from_secs_f64((end - utils::now()).max(0.0));
            match tokio::time::timeout(left, session.ask(body.clone(), Kind::Read)).await {
                Ok(Ok(Ok(data))) => return Ok(data),
                Ok(Ok(Err(e @ (Failure::Refused(..) | Failure::KeyLost(_))))) => return Err(e),
                Err(_) => return Err(self.late()),
                _ if utils::now() > end => return Err(self.late()),
                _ => super::pause(POOL_LOOK_AGAIN).await,
            }
        }
    }
}
