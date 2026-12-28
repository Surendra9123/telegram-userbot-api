// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::crypt::Key;
use super::way::{self, Open};
use super::{bytes_at, i32_at, i64_at, open_stream, pause, u32_at, within, Answer, Failure};
use crate::util;
use bytes::{Buf, BytesMut};
use grammers_tl_types as tl;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::os::fd::AsRawFd;
use std::rc::Rc;
use std::time::Duration;
use tl::{Deserializable, Identifiable};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, Notify};

const CONTAINER: u32 = 0x73f1f8dc;
const RESULT: u32 = 0xf35c6d01;
const RPC_ERROR: u32 = tl::types::RpcError::CONSTRUCTOR_ID;
const GZIP: u32 = 0x3072cfa1;
const PONG: u32 = tl::types::Pong::CONSTRUCTOR_ID;
const ACKS: u32 = tl::types::MsgsAck::CONSTRUCTOR_ID;
const VECTOR: u32 = 0x1cb5c415;
const BAD_SALT: u32 = tl::types::BadServerSalt::CONSTRUCTOR_ID;
const BAD_MSG: u32 = tl::types::BadMsgNotification::CONSTRUCTOR_ID;
const NEW_SESSION: u32 = tl::types::NewSessionCreated::CONSTRUCTOR_ID;
const DETAILS: u32 = tl::types::MsgDetailedInfo::CONSTRUCTOR_ID;
const NEW_DETAILS: u32 = tl::types::MsgNewDetailedInfo::CONSTRUCTOR_ID;
const RESEND_PLEASE: u32 = tl::types::MsgResendReq::CONSTRUCTOR_ID;
const STATE_PLEASE: u32 = tl::types::MsgsStateReq::CONSTRUCTOR_ID;
const STATE: u32 = tl::types::MsgsStateInfo::CONSTRUCTOR_ID;
const SALTS: u32 = tl::types::FutureSalts::CONSTRUCTOR_ID;
const SALTS_PLEASE: u32 = tl::functions::GetFutureSalts::CONSTRUCTOR_ID;
const PING: u32 = tl::functions::PingDelayDisconnect::CONSTRUCTOR_ID;

const DISCONNECT_AFTER: i32 = 35;
const RESEND_LIMIT: u32 = 3;
const ODD_CODE: u32 = 10_000;
const BOX_BYTES: usize = 28_000;
const BOXES_KEPT: usize = 300;
const CLOCK_SLACK: f64 = 5.0;
const SALTS_WANTED: u32 = 64;
const SALTS_LEFT: usize = 4;
const SALTS_ASK_EVERY: f64 = 60.0;
const SALT_MARGIN: f64 = 60.0;
const START: usize = 28;
const FIRST: usize = START + 40;
const BIGGEST_PACKET: usize = 1 << 24;
const ACKS_TOGETHER: usize = 100;
const TICK: Duration = Duration::from_millis(20);
const CONNECT_LIMIT: f64 = 4.0;
const GRACE: f64 = 3.0;
const PING_BUSY: f64 = 1.0;
const PING_IDLE: f64 = 5.0;
const BUSY_FOR: f64 = 300.0;
const READ_AGAIN_AFTER: f64 = 8.0;
const BULK_AGAIN_AFTER: f64 = 15.0;
const BULK_PATIENCE: f64 = 2.0;
const READ_SIZE: usize = 1 << 14;
const BULK_READ_SIZE: usize = 1 << 18;
const LOST_KEYS: u32 = 3;
const YOUNG_LOST_KEYS: u32 = 9;
const YOUNG_KEY: f64 = 60.0;
const FLOOD_RETRY: f64 = 3.0;
const FLOOD_RETRY_MAX: f64 = 10.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Read,
    Numbered,
    Once,
}

pub enum Event {
    Updates(usize, Vec<u8>),
    Up,
    KeyLost([u8; 8], String),
}

pub struct Clock {
    salt: i64,
    salts: Vec<(f64, i64)>,
    salts_asked: f64,
    offset: i128,
}

impl Clock {
    pub fn new(salt: i64) -> Self {
        Clock { salt, salts: Vec::new(), salts_asked: f64::NEG_INFINITY, offset: util::wall_offset_ns() }
    }

    pub fn time(&self) -> f64 {
        (util::mono_ns() + self.offset) as f64 / 1e9
    }

    fn use_salt(&mut self, salt: i64) {
        if self.salt != salt {
            self.salt = salt;
            self.salts.clear();
        }
    }

    fn learn_salts(&mut self, found: &tl::types::FutureSalts) {
        let ahead = self.time() - found.now as f64;
        let start = |s: &tl::types::FutureSalt| s.valid_since as f64 + ahead + SALT_MARGIN.min((s.valid_until - s.valid_since) as f64 / 4.0);
        self.salts = found.salts.0.iter().map(|s| (start(s), s.salt)).collect();
        self.salts.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.renew_salt();
    }

    fn renew_salt(&mut self) {
        let now = self.time();
        while let Some((_, salt)) = self.salts.pop_if(|s| s.0 <= now) {
            self.salt = salt;
        }
    }

    fn wants_salts(&mut self, now: f64) -> bool {
        let wants = self.salts.len() <= SALTS_LEFT && now - self.salts_asked > SALTS_ASK_EVERY;
        if wants {
            self.salts_asked = now;
        }
        wants
    }

    fn message_id(&self) -> i64 {
        let ns = util::mono_ns() + self.offset;
        let (secs, rest) = (ns.div_euclid(1_000_000_000), ns.rem_euclid(1_000_000_000));
        ((secs << 32 | (rest << 32) / 1_000_000_000) & !3) as i64
    }

    fn follow(&mut self, msg_id: i64) {
        self.offset = ((msg_id as i128 * 1_000_000_000) >> 32) - util::mono_ns();
    }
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

struct Lane {
    id: [u8; 8],
    numbered: u32,
    last_id: i64,
    waiting: BTreeMap<i64, Ask>,
    queue: Vec<Ask>,
    boxes: VecDeque<(i64, Vec<i64>)>,
    acks: Vec<i64>,
    checked: Vec<i64>,
    stream: Option<Rc<TcpStream>>,
    out: BytesMut,
    inbuf: Vec<u8>,
    greeted: bool,
    rtt: f64,
    jitter: f64,
    grace: f64,
    asked: f64,
    heard: f64,
    pinged: f64,
    resent: u32,
    moved: f64,
}

pub struct Setup {
    pub key: Rc<Key>,
    pub dc: i32,
    pub hello: Rc<Vec<u8>>,
    pub greeting: Rc<Vec<u8>>,
    pub clock: Rc<RefCell<Clock>>,
    pub phase: f64,
    pub index: usize,
    pub bulk: bool,
}

pub struct Session {
    setup: Setup,
    events: mpsc::UnboundedSender<Event>,
    lane: RefCell<Lane>,
    ready: Rc<Notify>,
    flush: Notify,
    stop: Notify,
    closed: Cell<bool>,
    pub lost: RefCell<Option<String>>,
    busy_at: Cell<f64>,
    born: f64,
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
            return (1.2 * self.rtt + 4.0 * self.jitter + 0.1).max(0.25);
        }
        (2.5 * self.rtt + 0.4).max(0.7)
    }

    fn start_over(&mut self) {
        self.id = util::random();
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
            id: util::random(),
            numbered: 0,
            last_id: 0,
            waiting: BTreeMap::new(),
            queue: Vec::new(),
            boxes: VecDeque::new(),
            acks: Vec::new(),
            checked: Vec::new(),
            stream: None,
            out: BytesMut::new(),
            inbuf: Vec::new(),
            greeted: false,
            rtt: 0.2,
            jitter: 0.05,
            grace: GRACE,
            asked: 0.0,
            heard: 0.0,
            pinged: 0.0,
            resent: 0,
            moved: 0.0,
        };
        let me = Rc::new(Session {
            setup,
            events,
            lane: RefCell::new(lane),
            ready,
            flush: Notify::new(),
            stop: Notify::new(),
            closed: Cell::new(false),
            lost: RefCell::new(None),
            busy_at: Cell::new(util::now()),
            born: util::now(),
        });
        tokio::task::spawn_local(me.clone().run());
        me
    }

    pub fn close(&self) {
        self.closed.set(true);
        self.stop.notify_one();
    }

    pub fn up(&self) -> Option<(f64, f64)> {
        let lane = self.lane.borrow();
        (lane.greeted && lane.stream.is_some()).then_some((lane.rtt, lane.heard))
    }

    pub fn connecting(&self) -> bool {
        self.lane.borrow().stream.is_some()
    }

    pub fn is_closed(&self) -> bool {
        self.closed.get()
    }

    pub fn load(&self) -> usize {
        let lane = self.lane.borrow();
        lane.waiting.len() + lane.queue.len()
    }

    pub fn busy(&self) {
        self.busy_at.set(util::now());
    }

    pub fn ask(&self, body: Rc<Vec<u8>>, kind: Kind) -> oneshot::Receiver<Answer> {
        let (tx, rx) = oneshot::channel();
        self.busy();
        self.lane.borrow_mut().queue.push(Ask { kind, body, reply: Reply::Give(tx), sent: 0.0, old: false, tries: 0 });
        self.send_queue();
        rx
    }

    async fn run(self: Rc<Self>) {
        let (mut fails, mut lost_keys, mut floods) = (0usize, 0u32, 0i32);
        let way = way::of(self.setup.key.id, false);
        while !self.closed.get() {
            let ways = way.addresses(self.setup.dc);
            let address = &ways[fails % ways.len()];
            let began = util::now();
            let why = match within((0.5 + 0.5 * fails as f64).clamp(1.0, CONNECT_LIMIT), open_stream(address)).await {
                Ok(stream) => match way.enter(&stream) {
                    Ok(open) => {
                        self.lane.borrow_mut().rtt = (util::now() - began).max(0.001);
                        let stream = Rc::new(stream);
                        self.begin(stream.clone(), fails);
                        let why = self.serve(&stream, &open).await;
                        self.end();
                        why
                    }
                    Err(e) => e,
                },
                Err(e) => e,
            };
            let was_up = self.lane.borrow_mut().greeted;
            self.lane.borrow_mut().greeted = false;
            if self.closed.get() {
                break;
            }
            crate::info!("[Telegram] connection to {}:{} ended: {why}", address.0, address.1);
            way.look_elsewhere(self.setup.dc);
            let rest = match &why {
                Failure::KeyLost(text) => {
                    lost_keys += 1;
                    if lost_keys >= if util::now() - self.born < YOUNG_KEY { YOUNG_LOST_KEYS } else { LOST_KEYS } {
                        *self.lost.borrow_mut() = Some(text.clone());
                        let _ = self.events.send(Event::KeyLost(self.setup.key.id, text.clone()));
                        break;
                    }
                    1.0
                }
                Failure::TooMany(_) => {
                    floods += 1;
                    (FLOOD_RETRY * 1.5f64.powi(floods.min(5) - 1)).min(FLOOD_RETRY_MAX)
                }
                _ => {
                    if was_up {
                        (fails, lost_keys, floods) = (0, 0, 0);
                    } else {
                        fails += 1;
                    }
                    if fails > 1 { (0.05 * 2f64.powi(fails.min(10) as i32)).min(1.0) } else { 0.0 }
                }
            };
            pause(rest).await;
        }
        let mut lane = self.lane.borrow_mut();
        let waiting: Vec<Ask> = std::mem::take(&mut lane.waiting).into_values().chain(std::mem::take(&mut lane.queue)).collect();
        drop(lane);
        waiting.into_iter().for_each(|a| a.answer(Err(Failure::down("the connection was closed"))));
    }

    fn begin(&self, stream: Rc<TcpStream>, fails: usize) {
        util::tune(stream.as_raw_fd());
        let now = util::now();
        let mut lane = self.lane.borrow_mut();
        lane.stream = Some(stream);
        lane.out = BytesMut::from(&[0xef][..]);
        lane.inbuf.clear();
        lane.greeted = false;
        lane.grace = GRACE * (1 + fails.min(3)) as f64;
        (lane.asked, lane.heard, lane.pinged) = (0.0, now, now);
        lane.checked = lane.waiting.keys().copied().collect();
        lane.waiting.values_mut().for_each(|a| a.old = true);
        let greeting = Ask { kind: Kind::Read, body: self.setup.greeting.clone(), reply: Reply::Greeting, sent: 0.0, old: false, tries: 0 };
        lane.queue.insert(0, greeting);
        let ids = lane.checked.clone();
        drop(lane);
        self.send_queue();
        if !ids.is_empty() {
            self.service(STATE_PLEASE, &ids);
        }
    }

    fn end(&self) {
        let mut lane = self.lane.borrow_mut();
        lane.stream = None;
        lane.out.clear();
        lane.waiting.retain(|_, a| !matches!(a.reply, Reply::Greeting));
        lane.queue.retain(|a| !matches!(a.reply, Reply::Greeting));
    }

    async fn serve(&self, stream: &TcpStream, open: &Open) -> Failure {
        let mut buf = vec![0u8; if self.setup.bulk { BULK_READ_SIZE } else { READ_SIZE }];
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            let flushing = !self.lane.borrow().out.is_empty();
            tokio::select! {
                ready = stream.readable() => {
                    if let Err(e) = ready {
                        return lost(e);
                    }
                    match stream.try_read(&mut buf) {
                        Ok(0) => return Failure::down("closed by Telegram"),
                        Ok(n) => {
                            open.answered();
                            if let Err(e) = self.on_data(&buf[..n]) {
                                return e;
                            }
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
                _ = self.flush.notified() => {}
                _ = tick.tick() => if let Some(why) = self.look() {
                    return why;
                },
                _ = self.stop.notified() => return Failure::down("closed"),
                _ = open.moved().notified() => return Failure::down("the network has changed"),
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

    fn look(&self) -> Option<Failure> {
        let now = util::now();
        let mut lane = self.lane.borrow_mut();
        let mut patience = lane.patience();
        if self.setup.bulk {
            patience = patience.max(BULK_PATIENCE);
            if let Some(confirmed) = lane.stream.as_ref().and_then(|s| util::still_sending(s.as_raw_fd())) {
                lane.moved = now;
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
        lane.take_back(&slow);
        let every = if now - self.busy_at.get() < BUSY_FOR { PING_BUSY } else { PING_IDLE };
        let turn = |at: f64| ((at - self.setup.phase) / every).floor();
        let due = turn(now) > turn(lane.pinged) || !lane.acks.is_empty();
        let queued = !lane.queue.is_empty();
        drop(lane);
        if queued {
            self.send_queue();
        } else if due {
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
        let now = util::now();
        let mut msg_id = clock.message_id().max(lane.last_id + 4);
        let mut plain = vec![0; FIRST];
        let mut inside = Vec::new();
        for mut ask in std::mem::take(&mut lane.queue) {
            if ask.unwanted() {
                continue;
            }
            let seq = (lane.numbered + inside.len() as u32) * 2 + 1;
            plain.extend_from_slice(&msg_id.to_le_bytes());
            plain.extend_from_slice(&seq.to_le_bytes());
            let hello: &[u8] = if lane.greeted { &[] } else { &self.setup.hello };
            plain.extend_from_slice(&((hello.len() + ask.body.len()) as u32).to_le_bytes());
            plain.extend_from_slice(hello);
            plain.extend_from_slice(&ask.body);
            (ask.sent, ask.old) = (now, false);
            ask.tries += 1;
            lane.waiting.insert(msg_id, ask);
            inside.push(msg_id);
            msg_id += 4;
            if plain.len() > BOX_BYTES {
                self.seal(&mut lane, &clock, std::mem::replace(&mut plain, vec![0; FIRST]), std::mem::take(&mut inside), &[], now);
                msg_id = lane.last_id + 4;
            }
        }
        if !inside.is_empty() {
            self.seal(&mut lane, &clock, plain, inside, &[], now);
        }
    }

    fn service(&self, kind: u32, ids: &[i64]) {
        let mut body = Vec::with_capacity(12 + ids.len() * 8);
        for n in [kind, VECTOR, ids.len() as u32] {
            body.extend_from_slice(&n.to_le_bytes());
        }
        ids.iter().for_each(|i| body.extend_from_slice(&i.to_le_bytes()));
        self.send_service(&[body]);
    }

    fn ping(&self) {
        let now = util::now();
        let greeted = self.lane.borrow().greeted;
        let mut clock = self.setup.clock.borrow_mut();
        clock.renew_salt();
        let salts = greeted && clock.wants_salts(now);
        drop(clock);
        if salts {
            let mut body = SALTS_PLEASE.to_le_bytes().to_vec();
            body.extend_from_slice(&SALTS_WANTED.to_le_bytes());
            return self.send_service(&[body]);
        }
        self.send_service(&[]);
    }

    fn send_service(&self, bodies: &[Vec<u8>]) {
        let mut lane = self.lane.borrow_mut();
        let clock = self.setup.clock.borrow();
        self.seal(&mut lane, &clock, vec![0; FIRST], Vec::new(), bodies, util::now());
    }

    fn seal(&self, lane: &mut Lane, clock: &Clock, mut plain: Vec<u8>, inside: Vec<i64>, bodies: &[Vec<u8>], now: f64) {
        let Some(stream) = lane.stream.clone() else { return };
        lane.numbered += inside.len() as u32;
        let seq = lane.numbered * 2;
        let mut msg_id = inside.last().map_or_else(|| clock.message_id().max(lane.last_id + 4), |i| i + 4);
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
        if !inside.is_empty() {
            lane.boxes.push_back((msg_id, inside));
            if lane.boxes.len() > BOXES_KEPT {
                lane.boxes.pop_front();
            }
        }
        let size = (plain.len() - START - 32) as u32;
        let head = &mut plain[START..FIRST];
        head[..8].copy_from_slice(&clock.salt.to_le_bytes());
        head[8..16].copy_from_slice(&lane.id);
        head[16..24].copy_from_slice(&msg_id.to_le_bytes());
        head[24..28].copy_from_slice(&seq.to_le_bytes());
        head[28..32].copy_from_slice(&size.to_le_bytes());
        head[32..36].copy_from_slice(&CONTAINER.to_le_bytes());
        head[36..40].copy_from_slice(&count.to_le_bytes());
        let gap = (16 - (plain.len() - START + 12) % 16) % 16 + 12;
        plain.extend_from_slice(&util::random::<32>()[..gap]);
        lane.pinged = now;
        if lane.asked == 0.0 {
            lane.asked = now;
        }
        let msg_key = self.setup.key.encrypt(&mut plain[START..]);
        plain[START - 24..START - 16].copy_from_slice(&self.setup.key.id);
        plain[START - 16..START].copy_from_slice(&msg_key);
        let words = (plain.len() - START + 24) / 4;
        let from = if words < 127 { START - 25 } else { START - 28 };
        if words < 127 {
            plain[from] = words as u8;
        } else {
            plain[from..from + 4].copy_from_slice(&((words as u32) << 8 | 127).to_le_bytes());
        }
        let data = &plain[from..];
        let done = if lane.out.is_empty() { stream.try_write(data).unwrap_or(0) } else { 0 };
        if done < data.len() {
            lane.out.extend_from_slice(&data[done..]);
            self.flush.notify_one();
        }
    }

    fn on_data(&self, data: &[u8]) -> Result<(), Failure> {
        let mut buf = {
            let mut lane = self.lane.borrow_mut();
            (lane.asked, lane.heard) = (0.0, util::now());
            std::mem::take(&mut lane.inbuf)
        };
        buf.extend_from_slice(data);
        let mut from = 0;
        while from < buf.len() {
            let (mut size, mut start) = (buf[from] as usize, from + 1);
            if size == 127 {
                if buf.len() < from + 4 {
                    break;
                }
                size = u32_at(&buf, from).unwrap_or(0) as usize >> 8;
                start = from + 4;
            }
            let end = start + size * 4;
            if end - start > BIGGEST_PACKET {
                return Err(damaged());
            }
            if buf.len() < end {
                break;
            }
            self.on_packet(&mut buf[start..end])?;
            from = end;
        }
        buf.drain(..from);
        let mut lane = self.lane.borrow_mut();
        lane.inbuf = buf;
        let soon = lane.greeted && (util::now() - lane.pinged > TICK.as_secs_f64() || lane.acks.len() > ACKS_TOGETHER);
        if let Some(stream) = &lane.stream {
            util::set_option(stream.as_raw_fd(), libc::TCP_QUICKACK, 1);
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
            let code = i32_at(packet, 0).unwrap_or(0);
            let text = format!("Telegram refused the connection with code {code}");
            return Err(match code {
                -404 => Failure::KeyLost(text),
                -429 => Failure::TooMany(text),
                _ => Failure::Down(text),
            });
        }
        let data = self.setup.key.decrypt(packet).ok_or_else(damaged)?;
        if data.get(8..16) != Some(&self.lane.borrow().id[..]) {
            return Err(damaged());
        }
        let (Some(msg_id), Some(seq), Some(size)) = (i64_at(data, 16), u32_at(data, 24), i32_at(data, 28)) else { return Err(damaged()) };
        let body = usize::try_from(size).ok().and_then(|n| data.get(32..32 + n)).ok_or_else(damaged)?;
        self.on_message(msg_id, seq, body, 0)
    }

    fn on_message(&self, msg_id: i64, seq: u32, body: &[u8], depth: u8) -> Result<(), Failure> {
        let Some(kind) = u32_at(body, 0) else { return Ok(()) };
        if depth > 4 {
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
        let number = |at: usize| i64_at(body, at).ok_or_else(damaged);
        match kind {
            RESULT => self.on_result(number(4)?, &body[12..])?,
            PONG => self.on_pong(msg_id, number(12)?),
            BAD_SALT => {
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
                self.setup.clock.borrow_mut().follow(msg_id);
                self.lane.borrow_mut().last_id = 0;
                self.again(bad)?;
            }
            NEW_SESSION => {
                let first = number(4)?;
                self.setup.clock.borrow_mut().use_salt(number(20)?);
                self.forgotten(first);
            }
            STATE => self.on_state(bytes_at(body, 12).ok_or_else(damaged)?)?,
            SALTS => {
                if let Ok(tl::enums::FutureSalts::Salts(found)) = tl::enums::FutureSalts::from_bytes(body) {
                    self.setup.clock.borrow_mut().learn_salts(&found);
                }
            }
            DETAILS | NEW_DETAILS => self.service(RESEND_PLEASE, &[number(if kind == DETAILS { 12 } else { 4 })?]),
            ACKS => {}
            _ => {
                self.busy();
                let _ = self.events.send(Event::Updates(self.setup.index, body.to_vec()));
            }
        }
        Ok(())
    }

    fn on_pong(&self, msg_id: i64, sent: i64) {
        let took = (util::now() - sent as f64 / 1e6).max(0.0);
        let mut lane = self.lane.borrow_mut();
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

    fn forgotten(&self, first: i64) {
        let mut lane = self.lane.borrow_mut();
        let ids: Vec<i64> = lane.waiting.keys().copied().filter(|i| *i < first).collect();
        for id in ids {
            let Some(ask) = lane.waiting.remove(&id) else { continue };
            if ask.old && ask.kind == Kind::Once {
                ask.answer(Err(Failure::Unsure));
            } else {
                lane.queue.push(ask);
            }
        }
        lane.checked.clear();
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
        (lane.resent, lane.moved) = (0, util::now());
        let mut refusal = None;
        if u32_at(data, 0) == Some(RPC_ERROR) {
            let code = i32_at(data, 4).ok_or_else(damaged)?;
            let text = String::from_utf8_lossy(bytes_at(data, 8).unwrap_or(b"UNREADABLE_ERROR")).into_owned();
            if text.starts_with("CONNECTION_") && ask.tries <= RESEND_LIMIT {
                lane.queue.push(ask);
                return Err(Failure::down(text));
            }
            refusal = Some(Failure::Refused(if code == 0 || code.unsigned_abs() >= ODD_CODE { 500 } else { code.abs() }, text));
        }
        if let Reply::Greeting = ask.reply {
            if let Some(why) = refusal.filter(Failure::login_gone) {
                drop(lane);
                *self.lost.borrow_mut() = Some(why.to_string());
                let _ = self.events.send(Event::KeyLost(self.setup.key.id, why.to_string()));
                self.close();
                return Err(why);
            }
            lane.greeted = true;
            drop(lane);
            let _ = self.events.send(Event::Up);
            self.ready.notify_waiters();
            return Ok(());
        }
        drop(lane);
        ask.answer(refusal.map_or_else(|| Ok(data.to_vec()), Err));
        Ok(())
    }
}
