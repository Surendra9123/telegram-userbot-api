// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::alone;
use super::kinds::Memory;
use super::rules::{Handler, Handlers};
use super::webhook::Hook;
use crate::constants::updates::{BOT, CATCH_UP_TRIES, CHANNELS_AT_ONCE, COMMON, COMPLAIN_EVERY, CONNECTION, COUNT_REST, GAP_WAIT, MARKS_KEPT, PATIENCE, SILENCE, TEXTS_IN_MEMORY, USUAL_FOR_BOTS, USUAL_LENGTH, USUAL_UPDATES, WATCH_EVERY};
use crate::shapes::recent::Recent;
use crate::storage::{Change, Position, Waiting};
use crate::utils;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use tokio::sync::Notify;

pub struct Step {
    pub pts: i64,
    count: i64,
    at: f64,
    pub own: bool,
    pub strange: bool,
    pub update: Option<Value>,
}

impl Step {
    pub fn new(numbers: &Value, own: bool) -> Self {
        let number = |name: &str| numbers[name].as_i64().unwrap_or(0);
        Step { pts: number("pts"), count: number("pts_count"), at: utils::now(), own, strange: false, update: None }
    }

    pub fn of_bot(update: Value, own: bool) -> Self {
        Step { pts: update["qts"].as_i64().unwrap_or(0) + 1, count: 1, at: utils::now(), own, strange: false, update: Some(update) }
    }
}

#[derive(Default)]
pub struct Line {
    pub pts: i64,
    behind: i64,
    pub wanted: bool,
    waiting: Vec<Step>,
    still: Vec<Value>,
    gap_since: Option<f64>,
    busy: bool,
    fails: u32,
    try_at: f64,
    pub sparse: bool,
    pub newest: i64,
    pub unplaced: Option<i64>,
}

#[derive(Default)]
struct Counted {
    last: i64,
    ahead: Vec<(i64, i64)>,
    gap_since: Option<f64>,
    try_at: f64,
}

struct Watched {
    until: f64,
    next: f64,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Mark {
    Pts(i64, i64),
    Message(i64, i64),
}

pub struct Held {
    pub before: u64,
    pub place: i64,
    pub pts: Option<i64>,
    pub update: Value,
}

struct Entry {
    id: i64,
    chat: i64,
    date: i64,
    size: u32,
    on_disk: bool,
    text: Option<Box<str>>,
    told: Option<(u64, Box<[i64]>)>,
}

pub type Wanted = (i64, Option<String>);

pub struct Inbox {
    is_bot: bool,
    skipping: bool,
    lines: HashMap<i64, Line>,
    moved: HashSet<i64>,
    date: i64,
    pub since: i64,
    counted: Counted,
    watched: HashMap<i64, Watched>,
    changed: bool,
    queue: VecDeque<Entry>,
    bytes: usize,
    in_memory: usize,
    light: i64,
    dropped: u64,
    expired: (u64, f64),
    most: usize,
    most_bytes: usize,
    seconds: i64,
    next: i64,
    allowed: Vec<String>,
    pub wake: Rc<Notify>,
    pub news: Rc<Notify>,
    pub reader: u64,
    pub at_once: bool,
    pub heard: f64,
    pub held: Vec<Held>,
    pub recent: Recent,
    pub memory: Memory,
    pub handlers: Option<(u64, Rc<Handlers>)>,
    pub acts: Vec<(Rc<Handler>, Value)>,
    pub acting: usize,
    pub unfinished: HashMap<i64, VecDeque<(String, Value)>>,
    pub begun: Vec<i64>,
    pub hook: Option<Rc<Hook>>,
    pub pending: Vec<Change>,
    stored: i64,
    rest_until: f64,
    marks: HashSet<Mark>,
    marks_order: VecDeque<Mark>,
    calls: BTreeSet<u64>,
    next_call: u64,
    complained: f64,
}

impl Line {
    fn drain(&mut self, forced: Option<f64>) -> Vec<Step> {
        let mut ready = Vec::new();
        if self.busy || self.pts == 0 {
            return ready;
        }
        self.waiting.sort_by_key(|s| (s.pts, s.pts - s.count));
        let mut left = Vec::new();
        for step in std::mem::take(&mut self.waiting) {
            let is_forced = forced.is_some_and(|began| step.at < began);
            if step.count == 0 && step.pts == self.pts {
                let body = step.update.clone().map_or(Value::Null, alone);
                if !self.still.contains(&body) {
                    self.still.push(body);
                    ready.push(step);
                }
            } else if step.pts <= self.pts {
                continue;
            } else if is_forced || step.pts - step.count == self.pts && !step.strange {
                self.pts = step.pts;
                self.still.clear();
                ready.push(step);
            } else {
                left.push(step);
            }
        }
        self.waiting = left;
        self.wanted |= self.waiting.iter().any(|s| s.strange);
        self.gap_since = if self.waiting.is_empty() { None } else { self.gap_since.or(Some(utils::now())) };
        ready
    }

    fn place_first(&mut self) {
        if let (0, Some(first)) = (self.pts, self.waiting.iter().map(|s| s.pts - s.count).min()) {
            (self.pts, self.unplaced) = (first.max(1), None);
        }
    }

    fn let_go(&mut self) -> Vec<Step> {
        self.behind = self.fetched_to();
        self.drain(Some(f64::INFINITY))
    }

    pub fn fetched_to(&self) -> i64 {
        if self.behind > 0 { self.behind } else { self.pts }
    }

    pub fn is_ahead(&self) -> bool {
        self.behind > 0
    }

    fn due_at(&self) -> Option<f64> {
        if self.busy {
            return None;
        }
        let gap = self.gap_since.map(|t| t + GAP_WAIT);
        let start = if self.wanted { Some(0.0) } else { gap };
        start.map(|t| t.max(self.try_at))
    }
}

impl Counted {
    fn go_on(&mut self) {
        while let Some((_, last)) = self.ahead.first().copied().filter(|(first, _)| *first <= self.last + 1) {
            self.last = self.last.max(last);
            self.ahead.remove(0);
        }
        self.gap_since = if self.ahead.is_empty() { None } else { self.gap_since.or(Some(utils::now())) };
    }

    fn give_up(&mut self, now: f64) {
        self.last = self.ahead.iter().map(|(_, last)| *last).fold(self.last, i64::max);
        self.ahead.clear();
        (self.gap_since, self.try_at) = (None, now + COUNT_REST);
    }

    fn start(&mut self, last: i64) {
        self.last = self.last.max(last);
        self.go_on();
    }
}

impl Inbox {
    pub fn counts(&self) -> impl Iterator<Item = (&'static str, usize)> {
        let own = [("channel positions", self.lines.len()), ("update marks", self.marks.len()), ("KB of waiting updates", self.in_memory >> 10)];
        own.into_iter().chain(self.recent.counts()).chain(self.memory.counts())
    }

    pub fn load(is_bot: bool, state: &Value, channels: HashMap<i64, Position>, updates: Vec<Waiting>, rooms: Vec<(i64, String)>) -> Self {
        let number = |name: &str| state[name].as_i64().unwrap_or(0);
        let mut lines: HashMap<i64, Line> = channels.into_iter().map(|(id, at)| (id, Line { pts: at.pts as i64, newest: at.newest as i64, ..Line::default() })).collect();
        lines.insert(COMMON, Line { pts: number("pts"), wanted: true, ..Line::default() });
        lines.insert(BOT, Line { pts: number("qts") + 1, ..Line::default() });
        let last = updates.last().map_or(0, |u| u.id);
        Inbox {
            is_bot,
            skipping: false,
            lines,
            moved: HashSet::new(),
            date: number("date"),
            since: number(if state["at"].is_i64() { "at" } else { "date" }),
            counted: Counted::default(),
            watched: HashMap::new(),
            changed: false,
            bytes: updates.iter().map(|u| u.size).sum(),
            in_memory: 0,
            light: last,
            dropped: 0,
            expired: (0, f64::NEG_INFINITY),
            most: usize::MAX,
            most_bytes: usize::MAX,
            seconds: i64::MAX,
            queue: updates.into_iter().map(|u| Entry { id: u.id, chat: u.chat, date: u.date, size: u.size as u32, on_disk: true, text: None, told: None }).collect(),
            next: number("next").max(last + 1),
            allowed: state["allowed"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect(),
            wake: Rc::new(Notify::new()),
            news: Rc::new(Notify::new()),
            reader: 0,
            at_once: false,
            heard: utils::now(),
            held: Vec::new(),
            recent: Recent::default(),
            memory: Memory::load(rooms),
            handlers: None,
            acts: Vec::new(),
            acting: 0,
            unfinished: HashMap::new(),
            begun: Vec::new(),
            hook: Hook::saved(&state["webhook"]),
            pending: Vec::new(),
            stored: last,
            rest_until: 0.0,
            marks: HashSet::new(),
            marks_order: VecDeque::new(),
            calls: BTreeSet::new(),
            next_call: 1,
            complained: f64::NEG_INFINITY,
        }
    }

    pub fn line(&mut self, place: i64) -> &mut Line {
        self.lines.entry(place).or_default()
    }

    pub fn feed(&mut self, place: i64, step: Step) -> Vec<Step> {
        let line = self.lines.entry(place).or_default();
        if line.pts == 0 && place > COMMON && line.unplaced.is_none() {
            line.pts = (step.pts - step.count).max(1);
        }
        line.waiting.push(step);
        let mut ready = line.drain((line.behind > 0).then_some(f64::INFINITY));
        if line.sparse && !line.busy && !line.waiting.is_empty() && !line.waiting.iter().any(|s| s.strange) {
            ready.extend(line.let_go());
            (line.wanted, line.try_at) = (true, line.try_at.max(utils::now() + GAP_WAIT));
        }
        if line.gap_since.is_some() || line.wanted {
            self.news.notify_one();
        }
        self.advanced(place, !ready.is_empty());
        ready
    }

    fn advanced(&mut self, place: i64, really: bool) {
        if really && place <= COMMON {
            self.changed = true;
        } else if really {
            self.moved.insert(place);
        }
    }

    pub fn begin_at(&mut self, place: i64, pts: i64) {
        if self.line(place).pts == 0 {
            self.move_to(place, pts);
        }
    }

    pub fn move_to(&mut self, place: i64, pts: i64) {
        let line = self.line(place);
        (line.pts, line.behind) = (pts, 0);
        line.still.clear();
        self.advanced(place, true);
    }

    pub fn fetched(&mut self, place: i64, pts: i64, last: bool) {
        let line = self.line(place);
        match (line.behind > 0, last) {
            (false, _) => line.pts = pts,
            (true, false) => line.behind = pts,
            (true, true) => (line.pts, line.behind) = (line.pts.max(pts), 0),
        }
        line.still.clear();
        self.advanced(place, true);
    }

    pub fn held_in(&self, place: i64, from: i64, to: i64) -> (Vec<Value>, i64) {
        let mut all: Vec<&Step> = self.lines.get(&place).into_iter().flat_map(|l| &l.waiting).filter(|s| s.pts > from && s.pts <= to).collect();
        all.sort_by_key(|s| (s.pts, !s.own));
        all.dedup_by(|later, first| later.pts == first.pts && later.count > 0 && first.count > 0);
        (all.iter().filter(|s| !s.own).filter_map(|s| s.update.clone()).collect(), all.iter().map(|s| s.count).sum())
    }

    pub fn take_early(&mut self, place: i64, to: i64) -> Vec<Step> {
        let line = self.line(place);
        let (mut early, later): (Vec<Step>, Vec<Step>) = std::mem::take(&mut line.waiting).into_iter().partition(|s| s.pts <= to);
        line.waiting = later;
        early.sort_by_key(|s| (s.pts, !s.own));
        early.dedup_by(|later, first| later.pts == first.pts && later.count > 0 && first.count > 0);
        early
    }

    pub fn count(&mut self, first: i64, last: i64) {
        let counted = &mut self.counted;
        if last == 0 || counted.last > 0 && last <= counted.last {
            return;
        }
        if counted.last == 0 {
            counted.last = last;
            return;
        }
        counted.ahead.push((first, last));
        counted.ahead.sort_unstable();
        counted.go_on();
        if counted.gap_since.is_some() {
            self.news.notify_one();
        }
    }

    pub fn count_from(&mut self, last: i64) {
        self.counted.start(last);
    }

    pub fn watch(&mut self, place: i64, seconds: f64) {
        if seconds <= 0.0 {
            self.watched.remove(&place);
            return;
        }
        let now = utils::now();
        self.watched.insert(place, Watched { until: now + seconds, next: now });
        self.news.notify_one();
    }

    pub fn watches(&self, place: i64) -> bool {
        self.watched.contains_key(&place)
    }

    pub fn watched(&self) -> usize {
        self.watched.len()
    }

    pub fn looked(&mut self, place: i64, rest: Option<f64>) {
        if let Some(watched) = self.watched.get_mut(&place) {
            watched.next = utils::now() + rest.unwrap_or(WATCH_EVERY);
        }
    }

    pub fn hurry(&mut self) {
        for line in self.lines.values_mut() {
            (line.fails, line.try_at) = (0, 0.0);
        }
        self.line(COMMON).wanted = true;
        self.news.notify_one();
    }

    pub fn is_behind(&self, place: i64) -> bool {
        self.lines.get(&place).is_some_and(|l| l.behind > 0)
    }

    pub fn is_ahead(&self) -> bool {
        self.lines.values().any(|l| l.waiting.iter().any(|s| s.own) || l.behind > 0 && !self.marks.is_empty())
    }

    pub fn due(&mut self, now: f64) -> (Vec<i64>, Vec<(i64, Vec<Step>)>, f64) {
        if now - self.heard > SILENCE {
            self.heard = now;
            self.line(COMMON).wanted = true;
        }
        let mut next = f64::INFINITY;
        if let Some(at) = self.counted.gap_since.map(|t| (t + GAP_WAIT).max(self.counted.try_at)) {
            if at <= now {
                self.counted.give_up(now);
                self.line(COMMON).wanted = true;
            } else {
                next = at - now;
            }
        }
        self.watched.retain(|_, watched| watched.until > now);
        for (place, watched) in &mut self.watched {
            if watched.next <= now {
                watched.next = now + WATCH_EVERY;
                let line = self.lines.entry(*place).or_default();
                line.wanted = true;
                if line.pts == 0 && line.unplaced.is_none() {
                    line.unplaced = Some(utils::wall() as i64);
                }
            }
            next = next.min(watched.next - now);
        }
        let line = self.line(BOT);
        match line.due_at() {
            Some(at) if at <= now => {
                (line.wanted, line.gap_since) = (false, None);
                self.line(COMMON).wanted = true;
            }
            Some(at) => next = next.min(at - now),
            None => {}
        }
        let mut free = CHANNELS_AT_ONCE.saturating_sub(self.lines.values().filter(|l| l.busy).count());
        let (mut due, mut loose) = (Vec::new(), Vec::new());
        for (place, line) in self.lines.iter_mut().filter(|(place, _)| **place != BOT) {
            let Some(at) = line.due_at() else { continue };
            if at > now {
                next = next.min(at - now);
            } else if *place != COMMON && now < self.rest_until {
                (line.wanted, line.try_at) = (true, self.rest_until);
                loose.push((*place, line.let_go()));
            } else if free > 0 || *place == COMMON {
                free = free.saturating_sub(1);
                (line.busy, line.wanted, line.gap_since) = (true, false, None);
                due.push(*place);
            }
        }
        if due.contains(&COMMON) {
            self.line(BOT).busy = true;
        }
        for (place, steps) in &loose {
            if !steps.is_empty() {
                self.moved.insert(*place);
            }
        }
        (due, loose, next)
    }

    pub fn caught_up(&mut self, place: i64, began: f64, failed: Option<(f64, bool)>, most: f64) -> (Vec<Step>, u32) {
        if let Some((wait, _)) = failed.filter(|(wait, _)| place > COMMON && *wait > PATIENCE) {
            self.rest_until = self.rest_until.max(utils::now() + wait);
        }
        let line = self.line(place);
        line.busy = false;
        if let Some((wait, refused)) = failed {
            line.fails += 1;
            line.wanted = true;
            line.try_at = utils::now() + wait.max((0.25 * 2f64.powi(line.fails.min(10) as i32)).min(most));
            let fails = line.fails;
            let is_hopeless = refused && (wait > PATIENCE || fails >= CATCH_UP_TRIES);
            if is_hopeless && place > COMMON {
                line.place_first();
            }
            if line.pts == 0 || line.behind == 0 && !is_hopeless {
                return (Vec::new(), fails);
            }
            let ready = line.let_go();
            self.advanced(place, !ready.is_empty());
            return (ready, fails);
        }
        (line.fails, line.try_at) = (0, 0.0);
        if place > COMMON {
            line.place_first();
        }
        let ready = line.drain(Some(began));
        self.advanced(place, !ready.is_empty());
        (ready, 0)
    }

    pub fn position(&mut self) -> (i64, i64, i64) {
        (self.line(COMMON).fetched_to(), self.line(BOT).fetched_to() - 1, self.date)
    }

    pub fn set_position(&mut self, state: &Value, last: bool) {
        let number = |name: &str| state[name].as_i64().unwrap_or(0);
        self.fetched(COMMON, number("pts").max(1), last);
        self.fetched(BOT, number("qts") + 1, last);
        self.date = number("date");
        self.since = if self.since == 0 { self.date } else { self.since };
        self.counted.start(number("seq"));
    }

    pub fn moved(&mut self) -> Vec<(i64, Position)> {
        let places: Vec<i64> = self.moved.drain().collect();
        places.into_iter().map(|place| (place, self.lines.get(&place).map_or(Position::default(), |l| Position { pts: l.fetched_to() as i32, newest: l.newest as i32 }))).collect()
    }

    pub fn changed(&mut self) -> Option<String> {
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        let (pts, qts, _) = self.position();
        let hook = self.hook.as_ref().map(|h| h.settings());
        Some(json!({ "pts": pts, "qts": qts, "date": self.date, "at": utils::wall() as i64, "next": self.next, "allowed": self.allowed, "webhook": hook }).to_string())
    }

    pub fn wants(&self, kind: &str) -> bool {
        if self.allowed.is_empty() { USUAL_UPDATES.contains(&kind) || self.is_bot && USUAL_FOR_BOTS.contains(&kind) } else { self.allowed.iter().any(|k| k == kind) }
    }

    pub fn allow(&mut self, kinds: Vec<String>) {
        if self.allowed != kinds {
            self.memory.is_up &= self.wants(CONNECTION) || !kinds.iter().any(|k| k == CONNECTION);
            self.allowed = kinds;
            self.changed = true;
        }
    }

    pub fn use_handlers(&mut self, handlers: Handlers) {
        self.allow(handlers.kinds());
        let number = self.handlers.as_ref().map_or(1, |old| old.0 + 1);
        self.handlers = Some((number, Rc::new(handlers)));
    }

    pub fn told(&self, id: i64, number: u64) -> Option<&[i64]> {
        let (of, told) = self.queue[self.place(id)?].told.as_ref()?;
        (*of == number).then_some(told)
    }

    pub fn push(&mut self, kind: &str, body: &Value, told: Option<(u64, Box<[i64]>)>) -> Option<(i64, i64, String)> {
        let (id, date) = (self.next, utils::wall() as i64);
        let text = format!("{{\"update_id\":{id},\"{kind}\":{body}}}");
        if self.queue.len() >= self.most || self.bytes + text.len() > self.most_bytes {
            self.dropped += 1;
            return None;
        }
        self.next += 1;
        self.changed = true;
        self.bytes += text.len();
        self.in_memory += text.len();
        let chat = body["chat"]["id"].as_i64().unwrap_or(0);
        self.queue.push_back(Entry { id, chat, date, size: text.len() as u32, on_disk: false, text: Some(text.as_str().into()), told });
        if self.at_once {
            self.wake.notify_waiters();
        }
        Some((id, date, text))
    }

    pub fn skip(&mut self) -> i64 {
        self.skipping = true;
        self.held.clear();
        self.unfinished.clear();
        self.memory.rooms.forget_waiting();
        for (place, line) in &mut self.lines {
            (line.pts, line.behind, line.wanted, line.gap_since) = (0, 0, *place == COMMON, None);
            (line.newest, line.unplaced) = (0, None);
            line.waiting.clear();
            line.still.clear();
            if *place > COMMON {
                self.moved.insert(*place);
            }
        }
        self.remove_first(self.queue.len());
        (self.changed, self.date, self.since, self.counted) = (true, 0, 0, Counted::default());
        self.news.notify_one();
        self.next
    }

    pub fn is_skipping(&self) -> bool {
        self.skipping
    }

    pub fn skipped(&mut self) {
        self.skipping = false;
        self.wake.notify_waiters();
    }

    pub fn is_placed(&mut self) -> bool {
        !self.skipping && self.position().0 > 0
    }

    pub fn room(&mut self, most: u64, bytes: u64, seconds: u64) {
        (self.most, self.most_bytes, self.seconds) = (most as usize, bytes as usize, seconds as i64);
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    fn lost(&mut self, entry: &Entry) {
        self.bytes -= entry.size as usize;
        self.in_memory -= entry.text.as_ref().map_or(0, |t| t.len());
    }

    fn remove_first(&mut self, count: usize) -> bool {
        for _ in 0..count {
            if let Some(entry) = self.queue.pop_front() {
                self.lost(&entry);
            }
        }
        if self.queue.capacity() > USUAL_LENGTH && self.queue.capacity() > 4 * self.queue.len() {
            self.queue.shrink_to(USUAL_LENGTH.max(2 * self.queue.len()));
        }
        count > 0
    }

    fn lighten(&mut self) {
        if self.in_memory <= TEXTS_IN_MEMORY {
            return;
        }
        let from = self.queue.partition_point(|e| e.id <= self.light);
        let mut all = true;
        for entry in self.queue.range_mut(from..) {
            if self.in_memory <= TEXTS_IN_MEMORY {
                break;
            }
            if entry.on_disk {
                self.in_memory -= entry.text.take().map_or(0, |t| t.len());
            } else {
                all = false;
            }
            if all {
                self.light = entry.id;
            }
        }
    }

    pub fn expire(&mut self) -> bool {
        let first = (utils::wall() as i64).saturating_sub(self.seconds);
        let count = self.queue.iter().take_while(|e| e.date < first).count();
        self.expired.0 += count as u64;
        self.remove_first(count)
    }

    pub fn expired(&mut self) -> Option<u64> {
        let (count, told_at) = self.expired;
        if count == 0 || utils::now() - told_at <= COMPLAIN_EVERY {
            return None;
        }
        self.expired = (0, utils::now());
        Some(count)
    }

    pub fn is_stored(&mut self, id: i64, on_disk: bool) {
        if on_disk {
            if let Some(i) = self.place(id) {
                self.queue[i].on_disk = true;
            }
            self.lighten();
        }
        if id > self.stored {
            self.stored = id;
            self.wake.notify_waiters();
        }
    }

    pub fn complain(&mut self) -> bool {
        let now = utils::now();
        let again = now - self.complained > COMPLAIN_EVERY;
        if again {
            self.complained = now;
        }
        again
    }

    pub fn oldest(&self) -> i64 {
        self.queue.front().map_or(self.next, |e| e.id)
    }

    pub fn confirm(&mut self, offset: i64) -> Option<i64> {
        let before = match offset {
            0 => return None,
            n if n < 0 => self.queue.len().checked_sub(n.unsigned_abs() as usize).and_then(|i| self.queue.get(i)).map_or(self.oldest(), |e| e.id),
            n => n,
        };
        let count = self.queue.iter().take_while(|e| e.id < before).count();
        self.remove_first(count).then_some(before)
    }

    pub fn first(&self, limit: usize) -> Vec<Wanted> {
        self.queue.iter().take_while(|e| self.at_once || e.id <= self.stored).take(limit).map(|e| (e.id, e.text.as_deref().map(str::to_string))).collect()
    }

    pub fn after(&self, seen: i64) -> Vec<(i64, i64)> {
        let from = self.queue.partition_point(|e| e.id <= seen);
        self.queue.range(from..).take_while(|e| e.id <= self.stored).map(|e| (e.id, e.chat)).collect()
    }

    fn place(&self, id: i64) -> Option<usize> {
        self.queue.binary_search_by_key(&id, |e| e.id).ok()
    }

    pub fn one(&self, id: i64) -> Option<Wanted> {
        self.place(id).map(|i| (id, self.queue[i].text.as_deref().map(str::to_string)))
    }

    pub fn delivered(&mut self, id: i64) -> bool {
        let taken = self.place(id).and_then(|i| self.queue.remove(i));
        taken.as_ref().inspect(|e| self.lost(e)).is_some()
    }

    pub fn allowed(&self) -> &[String] {
        &self.allowed
    }

    pub fn touch(&mut self) {
        self.changed = true;
    }

    pub fn set_hook(&mut self, hook: Option<Rc<Hook>>) {
        self.hook = hook;
        self.changed = true;
        self.wake.notify_waiters();
    }

    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    pub fn mark(&mut self, mark: Mark) {
        if self.marks.insert(mark.clone()) {
            self.marks_order.push_back(mark);
            if self.marks_order.len() > MARKS_KEPT {
                self.marks_order.pop_front().map(|old| self.marks.remove(&old));
            }
        }
    }

    pub fn is_own(&self, mark: &Mark) -> bool {
        self.marks.contains(mark)
    }

    pub fn open_call(&mut self) -> u64 {
        self.calls.insert(self.next_call);
        self.next_call += 1;
        self.next_call - 1
    }

    pub fn open_calls(&self) -> Option<u64> {
        (!self.calls.is_empty()).then_some(self.next_call)
    }

    pub fn close_call(&mut self, number: u64) -> Vec<Held> {
        self.calls.remove(&number);
        let oldest = self.calls.first().copied().unwrap_or(u64::MAX);
        let (free, held) = std::mem::take(&mut self.held).into_iter().partition(|h| h.before <= oldest);
        self.held = held;
        free
    }
}
