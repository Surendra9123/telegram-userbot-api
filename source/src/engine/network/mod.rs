// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod book;
pub mod dial;
pub mod disguise;
pub mod framing;
pub mod proxy;
pub mod relay;
pub mod talk;
pub mod way;

use super::{pause, Failure};
use crate::constants::network::{CLOSED, CLOSED_UNANSWERED, FORGIVE_AFTER, HIDDEN_PROXY, NEXT_ADDRESS_AFTER, NEXT_THROUGH_PROXY, NO_CONNECTION, SECRET_IN_DOUBT, UNFIT_FOR};
use crate::utils;
use crate::utils::web::Trust;
use book::Target;
use framing::{begin, Shape, Unwrap, Wrap};
use proxy::{Entry, Kind};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use tokio::net::TcpStream;
use tokio::task::JoinSet;

pub type Address = (String, u16);

struct Road {
    entry: Entry,
    six: bool,
}

pub struct Network {
    pub entries: Vec<Entry>,
    pub shape: Shape,
    pub trust: Rc<Trust>,
    hidden: Cell<bool>,
    roads: Vec<Road>,
    first: Cell<usize>,
    marks: RefCell<HashMap<(usize, Address), f64>>,
    raced: tokio::sync::Mutex<bool>,
}

pub struct Line {
    pub stream: TcpStream,
    pub start: Vec<u8>,
    pub wrap: Wrap,
    pub unwrap: Unwrap,
}

async fn straight(address: &Address) -> Result<TcpStream, Failure> {
    let ip: std::net::IpAddr = address.0.parse().map_err(|_| Failure::down(format!("wrong address {}", address.0)))?;
    TcpStream::connect((ip, address.1)).await.map_err(|e| Failure::down(e.to_string()))
}

impl Network {
    pub fn new(mut entries: Vec<Entry>, shape: Shape, trust: Rc<Trust>) -> Rc<Self> {
        if entries.is_empty() {
            entries.push(None);
        }
        let with_six = |e: &&Entry| e.as_ref().is_none_or(|p| !p.is_whole_road() && p.kind != Kind::Socks4);
        let road = |six: bool| move |e: &Entry| Road { entry: e.clone(), six };
        let roads = entries.iter().map(road(false)).chain(entries.iter().filter(with_six).map(road(true))).collect();
        Rc::new(Network { entries, shape, trust, hidden: Cell::new(false), roads, first: Cell::new(0), marks: Default::default(), raced: Default::default() })
    }

    pub fn is_direct(&self) -> bool {
        self.entries.iter().all(Option::is_none)
    }

    pub fn same(&self, other: &Network) -> bool {
        self.entries == other.entries && self.shape == other.shape && Rc::ptr_eq(&self.trust, &other.trust)
    }

    pub fn hide(&self, is_hidden: bool) {
        self.hidden.set(is_hidden);
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden.get()
    }

    pub fn told(&self, road: usize) -> String {
        if self.hidden.get() { HIDDEN_PROXY.into() } else { proxy::name(self.entry(road)) }
    }

    pub fn trouble(&self, road: usize, why: &Failure) -> Failure {
        match self.entry(road) {
            None => Failure::Down(format!("{NO_CONNECTION}: {why}")),
            Some(_) if self.hidden.get() => Failure::Down(format!("{NO_CONNECTION} over {HIDDEN_PROXY}")),
            Some(_) => {
                let text = format!("{NO_CONNECTION} over {}: {why}", self.told(road));
                if let Failure::Barred(_, is_sure) = why { Failure::Barred(text, *is_sure) } else { Failure::Down(text) }
            }
        }
    }

    pub fn unanswered(&self, road: usize, why: Failure) -> Failure {
        match &why {
            Failure::Down(_) | Failure::Timeout if self.entry(road).as_ref().is_some_and(|p| p.kind == Kind::MtProxy) => {
                let text = why.to_string();
                Failure::Barred(format!("{}; {SECRET_IN_DOUBT}", if text == CLOSED { CLOSED_UNANSWERED } else { &text }), false)
            }
            _ => why,
        }
    }

    pub fn shown(&self) -> String {
        self.entries.iter().map(proxy::name).collect::<Vec<_>>().join(", ")
    }

    pub fn entry(&self, road: usize) -> &Entry {
        &self.roads[road].entry
    }

    pub fn name(&self, road: usize) -> String {
        let Road { entry, six } = &self.roads[road];
        match entry {
            Some(p) if p.is_whole_road() => proxy::name(entry),
            Some(_) => format!("{} and {}", proxy::name(entry), family(*six)),
            None => family(*six).to_string(),
        }
    }

    fn targets(&self, road: usize, dc: i32, bulk: bool) -> Vec<Target> {
        let Road { entry, six } = &self.roads[road];
        if let Some(proxy) = entry.as_ref().filter(|p| p.is_whole_road()) {
            return vec![Target { media: bulk && book::has_media(dc), ..Target::plain((proxy.host.clone(), proxy.port)) }];
        }
        let mut out = book::targets(dc, *six, bulk);
        if entry.is_some() {
            out.sort_by_key(|t| (!t.media, !t.fixed));
        }
        let (marks, now) = (self.marks.borrow(), utils::now());
        let failed = |t: &Target| marks.get(&(road, t.address.clone())).copied().filter(|at| now - at < FORGIVE_AFTER).unwrap_or(f64::NEG_INFINITY);
        out.sort_by(|a, b| failed(a).total_cmp(&failed(b)));
        out
    }

    fn mark(&self, road: usize, target: &Target, rest: f64) {
        self.marks.borrow_mut().insert((road, target.address.clone()), utils::now() + rest);
    }

    fn late(&self, road: usize, target: &Target) {
        crate::debug!("[Telegram] {}:{} does not answer in time over {}.", target.address.0, target.address.1, self.name(road));
        self.mark(road, target, 0.0);
    }

    pub fn note(&self, road: usize, target: &Target, was_good: bool, unfit: bool) {
        if unfit {
            self.mark(road, target, UNFIT_FOR);
        } else if was_good {
            self.marks.borrow_mut().remove(&(road, target.address.clone()));
        } else {
            self.mark(road, target, 0.0);
        }
    }

    pub fn attempts(&self) -> Vec<usize> {
        let first = self.first.get();
        [first, first].into_iter().chain((0..self.roads.len()).filter(|r| *r != first)).collect()
    }

    pub async fn connect(self: &Rc<Self>, road: usize, dc: i32, bulk: bool, most: usize, limit: f64) -> Result<(Line, Target), Failure> {
        let mut left = self.targets(road, dc, bulk).into_iter().take(most);
        let mut newest = left.next().ok_or_else(|| Failure::down("no such data center"))?;
        let (mut tries, mut last) = (JoinSet::new(), Failure::Timeout);
        let step = if self.entry(road).is_some() { NEXT_THROUGH_PROXY } else { NEXT_ADDRESS_AFTER };
        let end = utils::now() + limit;
        let begin = |tries: &mut JoinSet<_>, target: Target| {
            let me = self.clone();
            tries.spawn_local(async move { (me.open(road, dc, &target).await, target) });
        };
        begin(&mut tries, newest.clone());
        loop {
            let rest = end - utils::now();
            if rest <= 0.0 {
                self.late(road, &newest);
                return Err(last);
            }
            let more = left.len() > 0;
            tokio::select! {
                done = tries.join_next() => match done {
                    Some(Ok((Ok(line), target))) => return Ok((line, target)),
                    Some(Ok((Err(e @ Failure::Barred(_, true)), _))) => return Err(e),
                    Some(Ok((Err(e), target))) => {
                        crate::debug!("[Telegram] {}:{} cannot be used over {}: {e}", target.address.0, target.address.1, self.name(road));
                        self.mark(road, &target, 0.0);
                        last = e;
                        if target != newest || !more {
                            if tries.is_empty() && !more {
                                return Err(last);
                            }
                            continue;
                        }
                    }
                    _ if more => {}
                    _ => return Err(last),
                },
                _ = pause(if more { rest.min(step) } else { rest }) => {
                    if !more {
                        continue;
                    }
                    self.late(road, &newest);
                }
            }
            if let Some(next) = left.next() {
                newest = next;
                begin(&mut tries, newest.clone());
            }
        }
    }

    async fn open(&self, road: usize, dc: i32, target: &Target) -> Result<Line, Failure> {
        let proxy = self.roads[road].entry.as_deref();
        let mut stream = match proxy {
            None => straight(&target.address).await?,
            Some(proxy) => dial::through(proxy, &target.address, &self.trust).await?,
        };
        let secret = proxy.and_then(|p| p.secret.as_ref()).or(target.secret.as_ref());
        let domain = proxy.and_then(|p| p.domain.as_ref());
        if let (Some(secret), Some(domain)) = (secret, domain) {
            disguise::greet(&mut stream, domain, &secret.key).await?;
        }
        let shape = Shape { hidden: self.shape.hidden || target.hidden, ..self.shape };
        let (start, wrap, unwrap) = begin(shape, secret, domain.is_some(), if target.media { -dc } else { dc });
        Ok(Line { stream, start, wrap, unwrap })
    }

    async fn quickest(self: &Rc<Self>, dc: i32, among: Range<usize>, but: Option<usize>) -> Option<usize> {
        let mut race = JoinSet::new();
        for road in among.filter(|r| Some(*r) != but) {
            let me = self.clone();
            race.spawn_local(async move { talk::probe(&me, road, dc).await.map(|_| road) });
        }
        while let Some(done) = race.join_next().await {
            if let Ok(Ok(road)) = done {
                return Some(road);
            }
        }
        None
    }

    pub async fn settle(self: &Rc<Self>, dc: i32) {
        if self.entries.len() < 2 {
            return;
        }
        let mut raced = self.raced.lock().await;
        if !std::mem::replace(&mut *raced, true) {
            let found = match self.quickest(dc, 0..self.entries.len(), None).await {
                None => self.quickest(dc, self.entries.len()..self.roads.len(), None).await,
                found => found,
            };
            if let Some(road) = found {
                self.first.set(road);
                crate::info!("[Telegram] {} is the quickest way.", self.name(road));
            }
        }
    }

    pub fn worked(&self, road: usize) {
        self.first.set(road);
    }
}

fn family(six: bool) -> &'static str {
    if six { "IPv6" } else { "IPv4" }
}
