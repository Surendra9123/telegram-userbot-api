// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::clock::Clock;
use super::crypto::Key;
use super::network::framing::{next, Unwrap, Wrap};
use super::network::way::{self, Open, Route, Way};
use super::network::{Line, Network};
use super::pool::hello_through;
use super::{bytes_at, i32_at, i64_at, no_entry, pause, u32_at, Answer, Failure, HEARD_AT};
use crate::constants::engine::{ACKS_TOGETHER, AWAY_SHARE, BOXES_KEPT, BOX_BYTES, BULK_AGAIN_AFTER, BULK_LOOK_EVERY, BULK_PATIENCE, BULK_READ_SIZE, BUSY_FOR, CLOCK_SLACK, CONNECT_LIMIT, DEEPEST_CONTAINER, DISCONNECT_AFTER, FAILS_AT_ONCE, FAILS_SHOWN, FIRST_MESSAGE_AT, FIRST_TRIES_SOONER, FLOOD_RETRY, FLOOD_RETRY_MAX, GRACE, LOST_KEYS, MOST_IN_BOX, PACKET_START, PING_BUSY, PING_IDLE, PONG_LATE, PROXY_LIMIT, READ_AGAIN_AFTER, READ_SIZE, REFUSED_WITHIN, REPEATED, RESEND_LIMIT, SALTS_WANTED, SEEN_KEPT, SHORTEST_REST, THANK_WITHIN, TRY_EVERY, TRY_RARELY, UNEVEN_PAUSES, UNSENT_LIMIT, YOUNG_KEY, YOUNG_LOST_KEYS};
use crate::constants::network::{ADDRESSES_AT_ONCE, BARRED_FOR_SURE, CLOSED, ROOM, WAY_JUDGED_EVERY};
use crate::constants::telegram::{ACKS, BAD_MSG, BAD_SALT, BIGGEST_PACKET, CONTAINER, DETAILS, GZIP, NEW_DETAILS, NEW_SESSION, PING, PONG, RESEND_PLEASE, RESULT, RPC_ERROR, SALTS, SALTS_PLEASE, STATE, STATE_PLEASE, UNUSUAL_CODE, VECTOR};
use crate::utils::{self, log, system};
use bytes::{Buf, BytesMut};
use grammers_tl_types as tl;
use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::collections::{BTreeMap, VecDeque};
use std::pin::pin;
use std::rc::Rc;
use std::time::Duration;
use tl::Deserializable;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, Notify};
use tokio::time::{sleep, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Read,
    Numbered,
    Once,
}

pub enum Event {
    Updates(usize, Vec<u8>),
    Up,
    KeyLost([u8; 8], String, bool),
}

enum Reply {
    Give(oneshot::Sender<Answer>),
    Greeting,
}

struct Ask {
    kind: Kind,
    body: Rc<Vec<u8>>,
    reply: Reply,
    sent: f64,
    old: bool,
    tries: u32,
}

impl Ask {
    fn unwanted(&self) -> bool {
        matches!(&self.reply, Reply::Give(tx) if tx.is_closed())
    }

    fn answer(self, answer: Answer) {
        if let Reply::Give(tx) = self.reply {
            let _ = tx.send(answer);
        }
    }
}

#[derive(Default)]
struct Seen(VecDeque<i64>);

impl Seen {
    fn is_new(&mut self, id: i64) -> Option<bool> {
        let mut at = self.0.len();
        if self.0.back().is_some_and(|last| *last >= id) {
            match self.0.binary_search(&id) {
                Ok(_) => return Some(false),
                Err(place) => at = place,
            }
        }
        if self.0.len() >= SEEN_KEPT {
            if at == 0 {
                return None;
            }
            self.0.pop_front();
            at -= 1;
        }
        self.0.insert(at, id);
        Some(true)
    }
}

struct Lane {
    id: [u8; 8],
    packets: Seen,
    news: Seen,
    numbered: u32,
    last_id: i64,
    waiting: BTreeMap<i64, Ask>,
    queue: Vec<Ask>,
    boxes: VecDeque<(i64, Vec<i64>)>,
    acks: Vec<i64>,
    checked: Vec<i64>,
    question: i64,
    questioned: f64,
    stream: Option<Rc<TcpStream>>,
    wrap: Wrap,
    unwrap: Unwrap,
    hello: Rc<Vec<u8>>,
    out: BytesMut,
    inbuf: Vec<u8>,
    greeted: bool,
    rtt: f64,
    jitter: f64,
    grace: f64,
    asked: f64,
    heard: f64,
    pinged: f64,
    unanswered: f64,
    ahead: Option<f64>,
    resent: u32,
    moved: f64,
    small: usize,
    look_at: f64,
}

pub struct Setup {
    pub who: String,
    pub key: Rc<Key>,
    pub net: Rc<Network>,
    pub dc: i32,
    pub hello: Rc<Vec<u8>>,
    pub greeting: Rc<Vec<u8>>,
    pub clock: Rc<RefCell<Clock>>,
    pub phase: f64,
    pub index: usize,
    pub bulk: bool,
    pub careful: bool,
}

pub struct Session {
    setup: Setup,
    events: mpsc::UnboundedSender<Event>,
    lane: RefCell<Lane>,
    ready: Rc<Notify>,
    flush: Notify,
    stop: Notify,
    wanted: Notify,
    closed: Cell<bool>,
    pub lost: RefCell<Option<String>>,
    pub trouble: RefCell<Option<Failure>>,
    pub hopeless: Cell<bool>,
    is_proven: Cell<bool>,
    busy_at: Cell<f64>,
    born: f64,
    place: RefCell<String>,
    began: Cell<f64>,
    wakes_at: Cell<f64>,
}

fn damaged() -> Failure {
    Failure::down("damaged packet")
}

fn lost(e: std::io::Error) -> Failure {
    Failure::down(e.to_string())
}

pub fn unzip(data: &[u8]) -> Result<Vec<u8>, Failure> {
    use std::io::Read;
    let packed = bytes_at(data, 4).ok_or_else(damaged)?;
    let mut out = Vec::new();
    match flate2::read::GzDecoder::new(packed).take(BIGGEST_PACKET as u64 * 4).read_to_end(&mut out) {
        Ok(_) => Ok(out),
        Err(e) => Err(Failure::down(format!("damaged packed answer ({e})"))),
    }
}

impl Lane {
    fn patience(&self) -> f64 {
        if !self.greeted {
            return self.grace;
        }
        if !self.waiting.is_empty() {
            return (1.2 * self.rtt + 4.0 * self.jitter + 0.1).max(1.5);
        }
        (2.5 * self.rtt + 0.4).max(1.5)
    }

    fn start_over(&mut self) {
        self.id = utils::random();
        (self.packets, self.news) = Default::default();
        (self.numbered, self.last_id, self.resent) = (0, 0, 0);
        self.boxes.clear();
        self.acks.clear();
        self.checked.clear();
        for (_, ask) in std::mem::take(&mut self.waiting) {
            match ask.reply {
                Reply::Greeting => {}
                _ if ask.kind == Kind::Once && ask.old => ask.answer(Err(Failure::Unsure)),
                _ => self.queue.push(ask),
            }
        }
    }

    fn take_back(&mut self, ids: &[i64]) {
        for id in ids {
            if let Some(ask) = self.waiting.remove(id) {
                self.queue.push(ask);
            }
        }
    }

    fn rejected(&mut self, bad: i64) -> Option<Vec<i64>> {
        if !self.boxes.iter().any(|(b, _)| *b == bad) {
            return None;
        }
        let mut found = Vec::new();
        self.boxes.retain_mut(|(b, inside)| {
            if *b >= bad {
                found.append(inside);
            }
            *b < bad
        });
        Some(found)
    }
}

impl Session {
    pub fn start(setup: Setup, events: mpsc::UnboundedSender<Event>, ready: Rc<Notify>) -> Rc<Self> {
        let lane = Lane {
            id: utils::random(),
            packets: Seen::default(),
            news: Seen::default(),
            numbered: 0,
            last_id: 0,
            waiting: BTreeMap::new(),
            queue: Vec::new(),
            boxes: VecDeque::new(),
            acks: Vec::new(),
            checked: Vec::new(),
            question: 0,
            questioned: 0.0,
            stream: None,
            wrap: Wrap::usual(),
            unwrap: Unwrap::usual(),
            hello: setup.hello.clone(),
            out: BytesMut::new(),
            inbuf: Vec::new(),
            greeted: false,
            rtt: 0.2,
            jitter: 0.05,
            grace: GRACE,
            asked: 0.0,
            heard: 0.0,
            pinged: 0.0,
            unanswered: 0.0,
            ahead: None,
            resent: 0,
            moved: 0.0,
            small: 0,
            look_at: f64::INFINITY,
        };
        let me = Rc::new(Session {
            setup,
            events,
            lane: RefCell::new(lane),
            ready,
            flush: Notify::new(),
            stop: Notify::new(),
            wanted: Notify::new(),
            closed: Cell::new(false),
            lost: RefCell::new(None),
            trouble: RefCell::new(None),
            hopeless: Cell::new(false),
            is_proven: Cell::new(false),
            busy_at: Cell::new(utils::now()),
            born: utils::now(),
            place: RefCell::default(),
            began: Cell::new(0.0),
            wakes_at: Cell::new(f64::INFINITY),
        });
        tokio::task::spawn_local(me.clone().run());
        me
    }

    pub fn name(&self) -> &str {
        &self.setup.who
    }

    pub fn number(&self) -> usize {
        self.setup.index + 1
    }

    pub fn close(&self) {
        if !self.closed.replace(true) {
            crate::debug!("{} is closed", self.name());
        }
        self.stop.notify_one();
    }

    pub fn up(&self) -> Option<(f64, f64)> {
        let lane = self.lane.borrow();
        (lane.greeted && lane.stream.is_some()).then_some((lane.rtt, lane.heard))
    }

    pub fn connecting(&self) -> bool {
        self.lane.borrow().stream.is_some()
    }

    pub fn takes_early(&self, kind: Kind) -> bool {
        self.connecting() && (kind == Kind::Read || self.is_proven.get())
    }

    pub fn is_closed(&self) -> bool {
        self.closed.get()
    }

    pub fn load(&self) -> usize {
        let lane = self.lane.borrow();
        lane.waiting.len() + lane.queue.len()
    }

    pub fn busy(&self) {
        self.busy_at.set(utils::now());
    }

    pub fn ask(&self, body: Rc<Vec<u8>>, kind: Kind) -> oneshot::Receiver<Answer> {
        let (tx, rx) = oneshot::channel();
        self.busy();
        self.lane.borrow_mut().queue.push(Ask { kind, body, reply: Reply::Give(tx), sent: 0.0, old: false, tries: 0 });
        self.send_queue();
        rx
    }

    async fn run(self: Rc<Self>) {
        let (mut fails, mut lost_keys, mut floods, mut good_at, mut most) = (0usize, 0u32, 0i32, utils::now(), ADDRESSES_AT_ONCE);
        self.setup.net.settle(self.setup.dc).await;
        if self.closed.get() {
            return;
        }
        let way = way::of(self.setup.key.id, &self.setup.net);
        let (mut is_new, mut is_refused, mut barred, mut is_doubtful) = (self.setup.careful, false, 0u32, false);
        let mut ended = Failure::down("the connection was closed");
        while !self.closed.get() {
            way.rest().await;
            let route = way.route();
            let limit = if route.is_direct() { (2.0 + 0.5 * fails as f64).min(CONNECT_LIMIT) } else { (3.0 + fails as f64).min(PROXY_LIMIT) };
            let began = utils::now();
            self.began.set(began);
            self.is_proven.set(route.is_direct() || way.has_worked());
            *self.place.borrow_mut() = format!("data center {} over {}", self.setup.dc, route.net.name(route.road));
            crate::debug!("{} to {} begins (try {}, limit {limit:.1} s).", self.name(), self.place.borrow(), fails + 1);
            let attempt = async {
                let (line, target) = route.net.connect(route.road, self.setup.dc, self.setup.bulk, most, limit).await.map_err(|e| (e, false))?;
                let open = way.enter(&route).map_err(|e| (e, false))?;
                let (ip, port) = &target.address;
                *self.place.borrow_mut() = format!("{ip}:{port} (data center {}) over {}", self.setup.dc, route.net.name(route.road));
                self.lane.borrow_mut().rtt = (utils::now() - began).max(0.001);
                let hello = hello_through(&self.setup.hello, route.net.entry(route.road));
                let stream = self.begin(line, hello, fails);
                let why = self.serve(&stream, &open).await;
                self.end(matches!(why, Failure::KeyLost(_) | Failure::TooMany(_)));
                let was_up = self.lane.borrow().greeted;
                let no_media = target.media && matches!(why, Failure::KeyLost(_));
                route.net.note(route.road, &target, was_up, no_media);
                let why = if no_media { Failure::down("this address does not know the login") } else { why };
                Err::<Infallible, _>((why, !open.has_answered()))
            };
            let look_on = async {
                self.look_on(&way, &route, barred >= BARRED_FOR_SURE).await;
                std::future::pending::<Infallible>().await
            };
            let (why, is_unanswered) = tokio::select! {
                Err(end) = attempt => end,
                never = look_on, if is_doubtful => match never {},
            };
            let was_up = self.lane.borrow_mut().greeted;
            self.lane.borrow_mut().greeted = false;
            if self.closed.get() {
                break;
            }
            let why = if is_unanswered && !way.has_left(&route) { route.net.unanswered(route.road, why) } else { why };
            let level = if was_up || fails < FAILS_SHOWN || fails.is_power_of_two() { log::INFO } else { log::DEBUG };
            let (what, load) = (if was_up { "ended after" } else { "failed after" }, self.load());
            crate::log_at!(level, "{} to {} {what} {}: {why}. {load} requests are waiting.", self.name(), self.place.borrow(), utils::duration(utils::now() - self.began.get()));
            barred = if let Failure::Barred(_, true) = why { barred + 1 } else { 0 };
            way.look_elsewhere(self.setup.dc, barred > 0);
            is_new &= !was_up;
            is_refused |= matches!(why, Failure::KeyLost(_) | Failure::TooMany(_) | Failure::Barred(..));
            *self.trouble.borrow_mut() = Some(route.net.trouble(route.road, &why));
            is_doubtful = !route.is_direct() && (is_new && is_refused || barred >= BARRED_FOR_SURE && !self.setup.bulk);
            if !is_doubtful {
                self.hopeless.set(false);
            }
            let rest = match &why {
                Failure::KeyLost(text) => {
                    lost_keys += 1;
                    if lost_keys >= if utils::now() - self.born < YOUNG_KEY { YOUNG_LOST_KEYS } else { LOST_KEYS } {
                        crate::info!("{} gives up because Telegram did not know the login {lost_keys} times.", self.name());
                        let is_sure = route.is_direct() || !self.setup.careful;
                        if is_sure {
                            *self.lost.borrow_mut() = Some(text.clone());
                        }
                        let _ = self.events.send(Event::KeyLost(self.setup.key.id, text.clone(), is_sure));
                        ended = if is_sure { why } else { route.net.trouble(route.road, &why) };
                        break;
                    }
                    1.0
                }
                Failure::TooMany(_) => {
                    floods += 1;
                    (FLOOD_RETRY * 1.5f64.powi(floods.min(5) - 1)).min(FLOOD_RETRY_MAX)
                }
                _ => {
                    let now = utils::now();
                    if was_up {
                        (fails, lost_keys, floods, good_at) = (0, 0, 0, now);
                    } else {
                        fails += 1;
                    }
                    most = if fails >= FAILS_AT_ONCE && now - began < REFUSED_WITHIN { 1 } else { ADDRESSES_AT_ONCE };
                    let usual = if fails > 1 { (0.05 * 2f64.powi(fails.min(10) as i32)).min(TRY_EVERY) } else { 0.0 };
                    let least = if barred >= BARRED_FOR_SURE { TRY_EVERY } else { 0.0 };
                    usual.max(least).max(((now - good_at) * AWAY_SHARE).min(TRY_RARELY) - (now - began))
                }
            };
            tokio::select! {
                _ = self.rest(rest, matches!(why, Failure::TooMany(_))) => {}
                _ = self.look_on(&way, &route, barred >= BARRED_FOR_SURE), if is_doubtful => {}
            }
        }
        let mut lane = self.lane.borrow_mut();
        let (waiting, queue) = (std::mem::take(&mut lane.waiting), std::mem::take(&mut lane.queue));
        drop(lane);
        for ask in waiting.into_values() {
            let why = if ask.old && ask.kind != Kind::Read { Failure::Unsure } else { ended.clone() };
            ask.answer(Err(why));
        }
        queue.into_iter().for_each(|ask| ask.answer(Err(ended.clone())));
    }

    async fn look_on(&self, way: &Rc<Way>, route: &Route, at_once: bool) {
        while !way.has_left(route) && self.up().is_none() {
            if way.is_vain() {
                self.hopeless.set(true);
                self.give_back();
            } else {
                way.look_elsewhere(self.setup.dc, at_once);
            }
            pause(WAY_JUDGED_EVERY).await;
        }
        self.hopeless.set(false);
    }

    fn give_back(&self) {
        let mut lane = self.lane.borrow_mut();
        let is_open = lane.stream.is_some();
        let is_ours = |ask: &Ask| matches!(ask.reply, Reply::Greeting);
        let is_safe = |ask: &Ask| !is_ours(ask) && (ask.kind == Kind::Read || !ask.old && !is_open);
        let (waiting, kept): (BTreeMap<_, _>, _) = std::mem::take(&mut lane.waiting).into_iter().partition(|(_, ask)| is_safe(ask));
        let (left, queue): (Vec<_>, _) = std::mem::take(&mut lane.queue).into_iter().partition(is_ours);
        (lane.waiting, lane.queue) = (kept, left);
        drop(lane);
        let Some(why) = self.trouble.borrow().clone() else { return };
        waiting.into_values().chain(queue).for_each(|ask| ask.answer(Err(why.clone())));
    }

    async fn rest(&self, seconds: f64, is_told: bool) {
        let uneven = if seconds < TRY_EVERY { 1.0 } else { 1.0 + UNEVEN_PAUSES * (f64::from(utils::random::<1>()[0]) / 127.5 - 1.0) };
        let least = if is_told { seconds } else { seconds.min(TRY_EVERY.max(seconds / FIRST_TRIES_SOONER)) };
        tokio::select! {
            _ = pause(least * uneven) => {}
            _ = self.stop.notified() => return,
        }
        if seconds > least && self.load() == 0 {
            tokio::select! {
                _ = pause((seconds - least) * uneven) => {}
                _ = self.wanted.notified() => {}
                _ = self.stop.notified() => {}
            }
        }
    }

    pub fn hurry(&self) {
        if !self.connecting() {
            self.wanted.notify_one();
        }
    }

    fn begin(&self, line: Line, hello: Rc<Vec<u8>>, fails: usize) -> Rc<TcpStream> {
        let stream = Rc::new(line.stream);
        system::tune(&stream);
        let now = utils::now();
        let mut lane = self.lane.borrow_mut();
        lane.stream = Some(stream.clone());
        (lane.wrap, lane.unwrap, lane.hello) = (line.wrap, line.unwrap, hello);
        lane.out = BytesMut::from(&line.start[..]);
        lane.inbuf.clear();
        lane.greeted = false;
        lane.grace = GRACE * (1 + fails.min(3)) as f64;
        (lane.asked, lane.heard, lane.pinged) = (0.0, now, now);
        (lane.unanswered, lane.ahead, lane.look_at) = (0.0, None, now);
        self.wakes_at.set(f64::INFINITY);
        let ids: Vec<i64> = lane.waiting.keys().copied().collect();
        let greeting = Ask { kind: Kind::Read, body: self.setup.greeting.clone(), reply: Reply::Greeting, sent: 0.0, old: false, tries: 0 };
        lane.queue.insert(0, greeting);
        drop(lane);
        self.send_queue();
        if !ids.is_empty() {
            self.question(ids);
        }
        stream
    }

    fn end(&self, is_refusal: bool) {
        let mut lane = self.lane.borrow_mut();
        if lane.greeted || !is_refusal {
            lane.waiting.values_mut().for_each(|a| a.old = true);
        }
        if let Some(stream) = lane.stream.take() {
            let _ = stream.set_zero_linger();
        }
        lane.out.clear();
        lane.waiting.retain(|_, a| !matches!(a.reply, Reply::Greeting));
        lane.queue.retain(|a| !matches!(a.reply, Reply::Greeting));
    }

    async fn serve(&self, stream: &TcpStream, open: &Open) -> Failure {
        let mut buf = vec![0u8; if self.setup.bulk { BULK_READ_SIZE } else { READ_SIZE }];
        let (mut alarm, mut news) = (pin!(sleep(Duration::ZERO)), pin!(self.flush.notified()));
        let (mut stop, mut moved) = (pin!(self.stop.notified()), pin!(open.moved().notified()));
        loop {
            let (flushing, next) = {
                let lane = self.lane.borrow();
                (!lane.out.is_empty(), self.next_look(&lane))
            };
            if next < self.wakes_at.get() {
                self.wakes_at.set(next);
                alarm.as_mut().reset(Instant::now() + Duration::from_secs_f64((next - utils::now()).max(SHORTEST_REST)));
            }
            tokio::select! {
                ready = stream.readable() => {
                    if let Err(e) = ready {
                        return lost(e);
                    }
                    match stream.try_read(&mut buf) {
                        Ok(0) => return Failure::down(CLOSED),
                        Ok(n) => {
                            if let Err(e) = self.on_data(&mut buf[..n]) {
                                return e;
                            }
                            open.answered();
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => return lost(e),
                    }
                }
                ready = stream.writable(), if flushing => {
                    if let Err(e) = ready.and_then(|_| self.flush_out(stream)) {
                        return lost(e);
                    }
                }
                _ = &mut news => news.set(self.flush.notified()),
                _ = &mut alarm => {
                    if let Some(why) = self.look() {
                        return why;
                    }
                    self.wakes_at.set(f64::INFINITY);
                }
                _ = &mut stop => return Failure::down("closed"),
                _ = &mut moved => return Failure::down("the network has changed"),
            }
        }
    }

    fn flush_out(&self, stream: &TcpStream) -> std::io::Result<()> {
        let mut lane = self.lane.borrow_mut();
        while !lane.out.is_empty() {
            match stream.try_write(&lane.out) {
                Ok(n) => {
                    lane.out.advance(n);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn patience(&self, lane: &Lane) -> f64 {
        if self.setup.bulk { lane.patience().max(BULK_PATIENCE) } else { lane.patience() }
    }

    fn is_busy(&self, at: f64) -> bool {
        at - self.busy_at.get() < BUSY_FOR
    }

    fn next_ping(&self, lane: &Lane) -> f64 {
        let turn = |every: f64| self.setup.phase + (((lane.pinged - self.setup.phase) / every).floor() + 1.0) * every;
        let soon = turn(PING_BUSY);
        if self.is_busy(soon) { soon } else { turn(PING_IDLE) }
    }

    fn next_look(&self, lane: &Lane) -> f64 {
        let mut next = lane.look_at.min(self.next_ping(lane));
        if lane.asked > 0.0 {
            next = next.min(lane.asked + self.patience(lane));
        }
        if !lane.acks.is_empty() || !lane.queue.is_empty() {
            next = next.min(lane.pinged + THANK_WITHIN);
        }
        next
    }

    fn look(&self) -> Option<Failure> {
        let now = utils::now();
        let mut lane = self.lane.borrow_mut();
        let patience = self.patience(&lane);
        if self.setup.bulk && (lane.asked > 0.0 || !lane.waiting.is_empty()) {
            if let Some((confirmed, left)) = lane.stream.as_ref().and_then(|s| system::still_sending(s)) {
                if left + lane.out.len() > lane.small {
                    lane.moved = now;
                }
                if lane.asked > 0.0 {
                    lane.asked = lane.asked.max(now - confirmed);
                }
            }
        }
        if lane.asked > 0.0 && now - lane.asked > patience {
            return Some(Failure::down(format!("no answer for {:.1}s", now - lane.asked)));
        }
        lane.waiting.retain(|_, a| !a.unwanted());
        let (again, moved) = if self.setup.bulk { (BULK_AGAIN_AFTER, lane.moved) } else { (READ_AGAIN_AFTER, 0.0) };
        let slow: Vec<i64> = lane.waiting.iter().filter(|(_, a)| a.kind == Kind::Read && now - a.sent.max(moved) > again).map(|(i, _)| *i).collect();
        if !slow.is_empty() {
            crate::debug!("{}: {} requests without an answer for {again} s are sent again.", self.name(), slow.len());
        }
        lane.take_back(&slow);
        let due = now >= self.next_ping(&lane) || !lane.acks.is_empty();
        let queued = !lane.queue.is_empty();
        let quiet = now - lane.questioned > READ_AGAIN_AFTER;
        let late: Vec<i64> = lane.waiting.iter().filter(|(_, a)| quiet && a.kind != Kind::Read && now - a.sent > READ_AGAIN_AFTER).map(|(i, _)| *i).collect();
        lane.look_at = match &lane.waiting {
            waiting if waiting.is_empty() => f64::INFINITY,
            _ if self.setup.bulk => now + BULK_LOOK_EVERY,
            waiting => waiting.values().map(|a| a.sent.max(if a.kind == Kind::Read { 0.0 } else { lane.questioned }) + READ_AGAIN_AFTER).fold(f64::INFINITY, f64::min),
        };
        drop(lane);
        if queued {
            self.send_queue();
        }
        if !late.is_empty() {
            self.question(late);
        } else if due && !queued {
            self.ping();
        }
        None
    }

    fn send_queue(&self) {
        let mut lane = self.lane.borrow_mut();
        if lane.stream.is_none() || lane.queue.is_empty() {
            return;
        }
        let clock = self.setup.clock.borrow();
        let now = utils::now();
        let mut msg_id = clock.message_id().max(lane.last_id + 4);
        let mut plain = vec![0; FIRST_MESSAGE_AT];
        let mut inside = Vec::new();
        let hello = if lane.greeted { Rc::default() } else { lane.hello.clone() };
        for mut ask in std::mem::take(&mut lane.queue) {
            if ask.unwanted() {
                continue;
            }
            let seq = (lane.numbered + inside.len() as u32) * 2 + 1;
            plain.extend_from_slice(&msg_id.to_le_bytes());
            plain.extend_from_slice(&seq.to_le_bytes());
            plain.extend_from_slice(&((hello.len() + ask.body.len()) as u32).to_le_bytes());
            plain.extend_from_slice(&hello);
            plain.extend_from_slice(&ask.body);
            (ask.sent, ask.old) = (now, false);
            ask.tries += 1;
            lane.waiting.insert(msg_id, ask);
            inside.push(msg_id);
            msg_id += 4;
            if plain.len() > BOX_BYTES || inside.len() >= MOST_IN_BOX {
                self.seal(&mut lane, &clock, std::mem::replace(&mut plain, vec![0; FIRST_MESSAGE_AT]), std::mem::take(&mut inside), &[], now);
                msg_id = lane.last_id + 4;
            }
        }
        if !inside.is_empty() {
            self.seal(&mut lane, &clock, plain, inside, &[], now);
        }
    }

    fn question(&self, ids: Vec<i64>) {
        let question = self.service(STATE_PLEASE, &ids);
        let mut lane = self.lane.borrow_mut();
        (lane.question, lane.questioned, lane.checked) = (question, utils::now(), ids);
    }

    fn service(&self, kind: u32, ids: &[i64]) -> i64 {
        let mut body = Vec::with_capacity(12 + ids.len() * 8);
        for n in [kind, VECTOR, ids.len() as u32] {
            body.extend_from_slice(&n.to_le_bytes());
        }
        ids.iter().for_each(|i| body.extend_from_slice(&i.to_le_bytes()));
        self.send_service(&[body])
    }

    fn ping(&self) {
        let now = utils::now();
        let greeted = self.lane.borrow().greeted;
        let mut clock = self.setup.clock.borrow_mut();
        clock.renew_salt();
        let salts = greeted && clock.wants_salts(now);
        drop(clock);
        if salts {
            let mut body = SALTS_PLEASE.to_le_bytes().to_vec();
            body.extend_from_slice(&SALTS_WANTED.to_le_bytes());
            self.send_service(&[body]);
            return;
        }
        self.send_service(&[]);
    }

    fn send_service(&self, bodies: &[Vec<u8>]) -> i64 {
        let mut lane = self.lane.borrow_mut();
        let clock = self.setup.clock.borrow();
        self.seal(&mut lane, &clock, vec![0; FIRST_MESSAGE_AT], Vec::new(), bodies, utils::now())
    }

    fn seal(&self, lane: &mut Lane, clock: &Clock, mut plain: Vec<u8>, inside: Vec<i64>, bodies: &[Vec<u8>], now: f64) -> i64 {
        let Some(stream) = lane.stream.clone() else { return 0 };
        lane.numbered += inside.len() as u32;
        let seq = lane.numbered * 2;
        let mut msg_id = inside.last().map_or_else(|| clock.message_id().max(lane.last_id + 4), |i| i + 4);
        let first = msg_id;
        let mut count = inside.len() as u32;
        let mut ping = PING.to_le_bytes().to_vec();
        ping.extend_from_slice(&((now * 1e6) as i64).to_le_bytes());
        ping.extend_from_slice(&DISCONNECT_AFTER.to_le_bytes());
        let acks = std::mem::take(&mut lane.acks);
        let mut thanks = Vec::new();
        if !acks.is_empty() {
            for n in [ACKS, VECTOR, acks.len() as u32] {
                thanks.extend_from_slice(&n.to_le_bytes());
            }
            acks.iter().for_each(|i| thanks.extend_from_slice(&i.to_le_bytes()));
        }
        for body in bodies.iter().chain([&thanks, &ping]).filter(|b| !b.is_empty()) {
            plain.extend_from_slice(&msg_id.to_le_bytes());
            plain.extend_from_slice(&seq.to_le_bytes());
            plain.extend_from_slice(&(body.len() as u32).to_le_bytes());
            plain.extend_from_slice(body);
            msg_id += 4;
            count += 1;
        }
        lane.last_id = msg_id;
        let has_asks = !inside.is_empty();
        if has_asks {
            lane.boxes.push_back((msg_id, inside));
            if lane.boxes.len() > BOXES_KEPT {
                lane.boxes.pop_front();
            }
        }
        let size = (plain.len() - PACKET_START - 32) as u32;
        let head = &mut plain[PACKET_START..FIRST_MESSAGE_AT];
        head[..8].copy_from_slice(&clock.salt.to_le_bytes());
        head[8..16].copy_from_slice(&lane.id);
        head[16..24].copy_from_slice(&msg_id.to_le_bytes());
        head[24..28].copy_from_slice(&seq.to_le_bytes());
        head[28..32].copy_from_slice(&size.to_le_bytes());
        head[32..36].copy_from_slice(&CONTAINER.to_le_bytes());
        head[36..40].copy_from_slice(&count.to_le_bytes());
        let gap = (16 - (plain.len() - PACKET_START + 12) % 16) % 16 + 12;
        plain.extend_from_slice(&utils::random::<32>()[..gap]);
        lane.pinged = now;
        if lane.asked == 0.0 {
            lane.asked = now;
        }
        if lane.unanswered == 0.0 {
            lane.unanswered = now;
        }
        let msg_key = self.setup.key.encrypt(&mut plain[PACKET_START..]);
        plain[PACKET_START - 24..PACKET_START - 16].copy_from_slice(&self.setup.key.id);
        plain[PACKET_START - 16..PACKET_START].copy_from_slice(&msg_key);
        let data = lane.wrap.wrap(&mut plain, ROOM);
        lane.small = if has_asks { 0 } else { lane.small + data.len() };
        if has_asks {
            lane.look_at = lane.look_at.min(now + if self.setup.bulk { BULK_LOOK_EVERY } else { READ_AGAIN_AFTER });
        }
        let done = if lane.out.is_empty() { stream.try_write(&data).unwrap_or(0) } else { 0 };
        if done < data.len() {
            lane.out.extend_from_slice(&data[done..]);
        }
        if done < data.len() || self.next_look(lane) < self.wakes_at.get() {
            self.flush.notify_one();
        }
        first
    }

    fn on_data(&self, data: &mut [u8]) -> Result<(), Failure> {
        let (mut buf, frame) = {
            let mut lane = self.lane.borrow_mut();
            (lane.asked, lane.heard) = (0.0, utils::now());
            HEARD_AT.set(lane.heard);
            let mut buf = std::mem::take(&mut lane.inbuf);
            lane.unwrap.take(data, &mut buf)?;
            (buf, lane.unwrap.frame)
        };
        let mut from = 0;
        while let Some((start, end, whole)) = next(frame, &buf[from..])? {
            self.on_packet(&mut buf[from + start..from + end])?;
            from += whole;
        }
        buf.drain(..from);
        let mut lane = self.lane.borrow_mut();
        lane.inbuf = buf;
        let soon = lane.greeted && (utils::now() - lane.pinged > THANK_WITHIN || lane.acks.len() > ACKS_TOGETHER);
        if let Some(stream) = &lane.stream {
            system::confirm_soon(stream);
        }
        let (queued, thanks) = (!lane.queue.is_empty(), !lane.acks.is_empty());
        drop(lane);
        if queued {
            self.send_queue();
        } else if soon && thanks {
            self.ping();
        }
        Ok(())
    }

    fn on_packet(&self, packet: &mut [u8]) -> Result<(), Failure> {
        if packet.len() < 56 {
            return Err(no_entry(i32_at(packet, 0).unwrap_or(0)));
        }
        let size = 24 + (packet.len() - 24) / 16 * 16;
        let data = self.setup.key.decrypt(&mut packet[..size]).ok_or_else(damaged)?;
        if data.get(8..16) != Some(&self.lane.borrow().id[..]) {
            return Err(damaged());
        }
        let (Some(msg_id), Some(seq), Some(size)) = (i64_at(data, 16), u32_at(data, 24), i32_at(data, 28)) else { return Err(damaged()) };
        let body = usize::try_from(size).ok().and_then(|n| data.get(32..32 + n)).ok_or_else(damaged)?;
        if msg_id & 1 == 0 {
            return Err(damaged());
        }
        let is_new = self.lane.borrow_mut().packets.is_new(msg_id);
        if let Some(is_new) = is_new {
            self.on_message(msg_id, seq, body, if is_new { 0 } else { REPEATED })?;
            return self.is_heard(msg_id);
        }
        crate::debug!("{} begins a new session because a packet from long ago came again.", self.name());
        self.lane.borrow_mut().start_over();
        Err(Failure::down("a packet from long ago came again"))
    }

    fn is_heard(&self, msg_id: i64) -> Result<(), Failure> {
        let lane = self.lane.borrow();
        let (Some(ahead), Some(stream)) = (lane.ahead, &lane.stream) else { return Ok(()) };
        let made = msg_id as f64 / 4294967296.0 - ahead;
        if self.setup.bulk || lane.unanswered == 0.0 || made - lane.unanswered < PONG_LATE.max(4.0 * lane.rtt) {
            return Ok(());
        }
        let unsent = lane.out.len() + system::still_sending(stream).map_or(0, |(_, left)| left);
        if unsent > UNSENT_LIMIT {
            return Ok(());
        }
        Err(Failure::down(format!("Telegram sends messages but has not answered a ping for {:.1}s", utils::now() - lane.unanswered)))
    }

    fn on_message(&self, msg_id: i64, seq: u32, body: &[u8], depth: u8) -> Result<(), Failure> {
        let Some(kind) = u32_at(body, 0) else { return Ok(()) };
        if depth % REPEATED > DEEPEST_CONTAINER {
            return Err(damaged());
        }
        if kind == GZIP {
            return self.on_message(msg_id, seq, &unzip(body)?, depth + 1);
        }
        if kind == CONTAINER {
            let mut at = 8;
            for _ in 0..i32_at(body, 4).ok_or_else(damaged)? {
                let (Some(inner), Some(seq), Some(size)) = (i64_at(body, at), u32_at(body, at + 8), u32_at(body, at + 12)) else { return Err(damaged()) };
                at += 16;
                self.on_message(inner, seq, body.get(at..at + size as usize).ok_or_else(damaged)?, depth + 1)?;
                at += size as usize;
            }
            return Ok(());
        }
        if seq & 1 == 1 {
            self.lane.borrow_mut().acks.push(msg_id);
        }
        if depth >= REPEATED {
            return Ok(());
        }
        let number = |at: usize| i64_at(body, at).ok_or_else(damaged);
        match kind {
            RESULT => self.on_result(number(4)?, &body[12..])?,
            PONG => self.on_pong(msg_id, number(12)?),
            BAD_SALT => {
                crate::debug!("{} got a new salt; the message is sent again.", self.name());
                self.setup.clock.borrow_mut().use_salt(number(20)?);
                self.again(number(4)?)?;
            }
            BAD_MSG => {
                let code = i32_at(body, 16).ok_or_else(damaged)?;
                let bad = number(4)?;
                if code != 16 && code != 17 {
                    let mut lane = self.lane.borrow_mut();
                    let ids = lane.rejected(bad).unwrap_or_default();
                    lane.take_back(&ids);
                    lane.waiting.values_mut().for_each(|a| a.old = true);
                    lane.start_over();
                    return Err(Failure::down(format!("message rejected with code {code}")));
                }
                crate::debug!("{}: Telegram rejected a message with code {code} because of its time.", self.name());
                self.setup.clock.borrow_mut().follow(msg_id);
                self.lane.borrow_mut().last_id = 0;
                self.again(bad)?;
            }
            NEW_SESSION => {
                let first = number(4)?;
                self.setup.clock.borrow_mut().use_salt(number(20)?);
                let count = self.forgotten(first);
                crate::debug!("{}: Telegram began a new session; {count} requests are sent again.", self.name());
            }
            STATE => {
                if number(4)? == self.lane.borrow().question {
                    self.on_state(bytes_at(body, 12).ok_or_else(damaged)?)?;
                }
            }
            SALTS => {
                if let Ok(tl::enums::FutureSalts::Salts(found)) = tl::enums::FutureSalts::from_bytes(body) {
                    self.setup.clock.borrow_mut().learn_salts(&found);
                }
            }
            DETAILS | NEW_DETAILS => {
                self.service(RESEND_PLEASE, &[number(if kind == DETAILS { 12 } else { 4 })?]);
            }
            ACKS => {}
            _ => {
                if self.lane.borrow_mut().news.is_new(msg_id) != Some(true) {
                    return Ok(());
                }
                self.busy();
                let _ = self.events.send(Event::Updates(self.setup.index, body.to_vec()));
            }
        }
        Ok(())
    }

    fn on_pong(&self, msg_id: i64, sent: i64) {
        let now = utils::now();
        let took = (now - sent as f64 / 1e6).max(0.0);
        let mut lane = self.lane.borrow_mut();
        let ahead = msg_id as f64 / 4294967296.0 - now;
        (lane.unanswered, lane.ahead) = (0.0, Some(lane.ahead.map_or(ahead, |known| known.max(ahead))));
        lane.jitter += ((took - lane.rtt).abs() - lane.jitter) * 0.2;
        lane.rtt += (took - lane.rtt) * if lane.greeted { 0.2 } else { 1.0 };
        let mut clock = self.setup.clock.borrow_mut();
        if took < 2.0 && (msg_id as f64 / 4294967296.0 - clock.time()).abs() > CLOCK_SLACK {
            clock.follow(msg_id);
        }
    }

    fn again(&self, bad: i64) -> Result<(), Failure> {
        let mut lane = self.lane.borrow_mut();
        let Some(ids) = lane.rejected(bad) else { return Ok(()) };
        lane.resent += 1;
        if lane.resent > RESEND_LIMIT {
            lane.take_back(&ids);
            return Err(Failure::down("Telegram keeps rejecting messages"));
        }
        lane.take_back(&ids);
        Ok(())
    }

    fn forgotten(&self, first: i64) -> usize {
        let mut lane = self.lane.borrow_mut();
        let ids: Vec<i64> = lane.waiting.keys().copied().filter(|i| *i < first).collect();
        let count = ids.len();
        for id in ids {
            let Some(ask) = lane.waiting.remove(&id) else { continue };
            if ask.old && ask.kind == Kind::Once {
                ask.answer(Err(Failure::Unsure));
            } else {
                lane.queue.push(ask);
            }
        }
        lane.checked.clear();
        count
    }

    fn on_state(&self, info: &[u8]) -> Result<(), Failure> {
        let mut lane = self.lane.borrow_mut();
        let checked = std::mem::take(&mut lane.checked);
        if checked.is_empty() {
            return Ok(());
        }
        if info.len() != checked.len() {
            lane.start_over();
            return Err(damaged());
        }
        let unknown = info.iter().filter(|state| (1..=3).contains(&(*state & 7))).count();
        crate::debug!("{}: Telegram never got {unknown} of {} requests.", self.name(), checked.len());
        for (id, state) in checked.iter().zip(info) {
            match state & 7 {
                1 if lane.waiting.get(id).is_some_and(|a| a.kind == Kind::Once) => {
                    if let Some(ask) = lane.waiting.remove(id) {
                        ask.answer(Err(Failure::Unsure));
                    }
                }
                1..=3 => lane.take_back(&[*id]),
                _ => {}
            }
        }
        Ok(())
    }

    fn on_result(&self, msg_id: i64, data: &[u8]) -> Result<(), Failure> {
        let whole;
        let data = if u32_at(data, 0) == Some(GZIP) {
            whole = unzip(data)?;
            &whole[..]
        } else {
            data
        };
        let mut lane = self.lane.borrow_mut();
        let Some(ask) = lane.waiting.remove(&msg_id) else { return Ok(()) };
        (lane.resent, lane.moved) = (0, utils::now());
        let mut refusal = None;
        if u32_at(data, 0) == Some(RPC_ERROR) {
            let code = i32_at(data, 4).ok_or_else(damaged)?;
            let text = String::from_utf8_lossy(bytes_at(data, 8).unwrap_or(b"UNREADABLE_ERROR")).into_owned();
            if text.starts_with("CONNECTION_") && ask.tries <= RESEND_LIMIT {
                lane.queue.push(ask);
                return Err(Failure::down(text));
            }
            refusal = Some(Failure::Refused(if code == 0 || code.unsigned_abs() >= UNUSUAL_CODE { 500 } else { code.abs() }, text));
        }
        if let Reply::Greeting = ask.reply {
            if let Some(why) = refusal.filter(Failure::login_gone) {
                drop(lane);
                *self.lost.borrow_mut() = Some(why.to_string());
                let _ = self.events.send(Event::KeyLost(self.setup.key.id, why.to_string(), true));
                self.close();
                return Err(why);
            }
            lane.greeted = true;
            let far = lane.rtt * 1000.0;
            drop(lane);
            let level = if self.setup.bulk { log::DEBUG } else { log::INFO };
            crate::log_at!(level, "{} to {} is up after {:.0} ms; answers take {far:.0} ms.", self.name(), self.place.borrow(), (utils::now() - self.began.get()) * 1000.0);
            let _ = self.events.send(Event::Up);
            self.ready.notify_waiters();
            return Ok(());
        }
        drop(lane);
        ask.answer(refusal.map_or_else(|| Ok(data.to_vec()), Err));
        Ok(())
    }
}
