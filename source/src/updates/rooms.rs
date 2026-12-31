// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{queue, save};
use crate::accounts::peers::id_in;
use crate::accounts::{first_dialogs, Account, ApiError};
use crate::constants::accounts::DIALOG_PAGES;
use crate::constants::updates::{ROOMS_ASKED_AT_ONCE, ROOMS_KEPT, ROOM_KEPT_FOR, ROOM_NOTED_EVERY, ROOM_PAUSE, ROOM_PAUSE_FAILED, ROOM_PAUSE_FOUND, ROOM_PAUSE_MAX, ROOM_SOUGHT_WITHIN, ROOM_WALK_LASTS};
use crate::methods::chats::info::full;
use crate::storage::Change;
use crate::utils;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::rc::Rc;
use std::time::Duration;

struct Room {
    chat: i64,
    call: Value,
    is_story: bool,
    seen: i64,
}

struct Walk {
    began: f64,
    pages: Vec<Value>,
    seen: usize,
    likely: VecDeque<i64>,
    later: VecDeque<i64>,
}

#[derive(Default)]
pub struct Rooms {
    known: HashMap<i64, Room>,
    moved: BTreeSet<i64>,
    waiting: HashMap<i64, VecDeque<(String, Value)>>,
    is_sought: bool,
    walk: Option<Walk>,
    rest_until: f64,
    pause: f64,
}

impl Rooms {
    pub fn load(saved: Vec<(i64, String)>) -> Self {
        let mut rooms = Self::default();
        for (chat, text) in saved {
            let call: Value = serde_json::from_str(&text).unwrap_or_default();
            rooms.opened(chat, &call, false);
            let seen = call["seen"].as_i64().unwrap_or(0);
            rooms.known.values_mut().filter(|room| room.chat == chat).for_each(|room| room.seen = seen);
        }
        rooms.moved.clear();
        rooms.tidy();
        rooms
    }

    pub fn opened(&mut self, chat: i64, call: &Value, is_story: bool) {
        let (Some(id), Some(hash)) = (call["id"].as_i64().filter(|_| chat != 0), call["access_hash"].as_i64()) else { return };
        if self.known.get(&id).is_some_and(|room| room.chat == chat && room.call["access_hash"] == hash && room.is_story == is_story) {
            return self.used(id);
        }
        self.known.retain(|_, room| room.chat != chat || room.is_story != is_story);
        self.known.insert(id, Room { chat, call: json!({ "_": "inputGroupCall", "id": id, "access_hash": hash }), is_story, seen: utils::wall() as i64 });
        if !is_story {
            self.moved.insert(chat);
        }
    }

    fn used(&mut self, id: i64) {
        let now = utils::wall() as i64;
        if let Some(room) = self.known.get_mut(&id).filter(|room| now - room.seen > ROOM_NOTED_EVERY) {
            room.seen = now;
            if !room.is_story {
                self.moved.insert(room.chat);
            }
        }
    }

    pub fn tidy(&mut self) {
        let over = utils::wall() as i64 - ROOM_KEPT_FOR;
        if self.known.len() <= ROOMS_KEPT && !self.known.values().any(|room| room.seen < over) {
            return;
        }
        let mut by_age: Vec<(i64, i64)> = self.known.iter().map(|(id, room)| (room.seen, *id)).collect();
        by_age.sort_unstable();
        let too_many = by_age.len().saturating_sub(ROOMS_KEPT);
        for (_, id) in by_age.into_iter().enumerate().take_while(|(n, (seen, _))| *n < too_many || *seen < over).map(|(_, old)| old) {
            self.closed(&json!({ "id": id }));
        }
    }


    pub fn closed(&mut self, call: &Value) {
        if let Some(room) = call["id"].as_i64().and_then(|id| self.known.remove(&id)).filter(|room| !room.is_story) {
            self.moved.insert(room.chat);
        }
    }

    pub fn of(&self, chat: i64) -> Option<Value> {
        self.known.values().find(|room| room.chat == chat && !room.is_story).map(|room| room.call.clone())
    }

    pub fn chat_in(&self, room: i64) -> Option<i64> {
        self.known.get(&room).map(|room| room.chat)
    }

    pub fn changes(&mut self) -> Vec<Change> {
        let moved = std::mem::take(&mut self.moved);
        moved.into_iter().map(|chat| Change::Room(chat, self.written(chat))).collect()
    }

    fn written(&self, chat: i64) -> Option<String> {
        let room = self.known.values().find(|room| room.chat == chat && !room.is_story)?;
        Some(json!({ "id": room.call["id"], "access_hash": room.call["access_hash"], "seen": room.seen }).to_string())
    }

    pub fn forget_waiting(&mut self) {
        self.waiting.clear();
    }

    fn walk(&mut self) -> &mut Walk {
        let now = utils::now();
        if self.walk.as_ref().is_some_and(|walk| now - walk.began > ROOM_WALK_LASTS) {
            self.walk = None;
        }
        self.walk.get_or_insert_with(|| Walk { began: now, pages: vec![first_dialogs(Some(1)), first_dialogs(Some(0))], seen: 0, likely: VecDeque::new(), later: VecDeque::new() })
    }

    fn rest(&mut self, done: &Result<bool, f64>) {
        let now = utils::now();
        match *done {
            Ok(true) => self.pause = 0.0,
            Ok(false) => self.pause = (2.0 * self.pause).clamp(ROOM_PAUSE, ROOM_PAUSE_MAX),
            Err(seconds) => self.rest_until = now + seconds.max(ROOM_PAUSE_FAILED),
        }
        let is_over = self.walk.as_ref().is_some_and(Walk::is_over);
        if done.is_ok() && is_over {
            self.walk = None;
            self.rest_until = now + self.pause.max(ROOM_PAUSE_FOUND);
        }
    }
}

impl Walk {
    fn next(&self) -> Option<i64> {
        self.likely.front().or(self.later.front().filter(|_| self.pages.is_empty())).copied()
    }

    fn asked(&mut self, chat: i64) {
        self.likely.retain(|other| *other != chat);
        self.later.retain(|other| *other != chat);
    }

    fn is_over(&self) -> bool {
        self.pages.is_empty() && self.next().is_none()
    }

    fn turn(&mut self, next: Option<Value>) {
        self.pages.pop();
        self.seen += 1;
        match next.filter(|_| self.seen < DIALOG_PAGES) {
            Some(next) => self.pages.push(next),
            None => self.seen = 0,
        }
    }
}

pub fn waits(me: &Account, kind: &str, body: &Value) -> bool {
    let Some(room) = body["video_chat_id"].as_str().and_then(|id| id.parse().ok()) else { return false };
    let Some(me) = me.itself().filter(|me| !me.is_bot) else { return false };
    let mut inbox = me.inbox.borrow_mut();
    let rooms = &mut inbox.memory.rooms;
    if let Some(line) = rooms.waiting.get_mut(&room) {
        line.push_back((kind.to_string(), body.clone()));
        return true;
    }
    if body["chat"].is_object() {
        rooms.used(room);
        return false;
    }
    if rooms.rest_until > utils::now() {
        return false;
    }
    rooms.waiting.insert(room, [(kind.to_string(), body.clone())].into());
    if !std::mem::replace(&mut rooms.is_sought, true) {
        inbox.acting += 1;
        tokio::task::spawn_local(find_chats(me.clone()));
    }
    true
}

async fn find_chats(me: Rc<Account>) {
    loop {
        let wanted: Vec<i64> = me.inbox.borrow().memory.rooms.waiting.keys().copied().collect();
        if wanted.is_empty() {
            break;
        }
        let began = utils::now();
        let done = tokio::time::timeout(Duration::from_secs_f64(ROOM_SOUGHT_WITHIN), seek(&me, &wanted)).await;
        me.inbox.borrow_mut().memory.rooms.rest(&done.unwrap_or(Err(0.0)));
        for room in wanted {
            let (line, chat) = {
                let rooms = &mut me.inbox.borrow_mut().memory.rooms;
                (rooms.waiting.remove(&room).unwrap_or_default(), rooms.chat_in(room))
            };
            let found = if chat.is_some() { "is known" } else { "is not found" };
            crate::info!("[{}] The chat of the video chat {room} {found} after {:.0} ms.", me.id, (utils::now() - began) * 1000.0);
            for (kind, mut body) in line {
                if let Some(chat) = chat.filter(|_| body["chat"].is_null()) {
                    body["chat"] = me.peers.borrow().chat(chat);
                }
                queue(&me, &kind, &body);
            }
        }
    }
    let mut inbox = me.inbox.borrow_mut();
    inbox.memory.rooms.is_sought = false;
    inbox.acting -= 1;
    drop(inbox);
    save(&me);
    me.inbox.borrow().news.notify_one();
}

async fn seek(me: &Rc<Account>, wanted: &[i64]) -> Result<bool, f64> {
    let refused = |e: ApiError| e.wait as f64;
    for _ in 0..ROOMS_ASKED_AT_ONCE {
        let (chat, page) = {
            let rooms = &mut me.inbox.borrow_mut().memory.rooms;
            if wanted.iter().all(|room| rooms.chat_in(*room).is_some()) {
                return Ok(true);
            }
            let walk = rooms.walk();
            (walk.next(), walk.pages.last().cloned())
        };
        match (chat, page) {
            (Some(chat), _) => {
                if let Err(e) = full(me, chat).await {
                    if e.wait > 0 {
                        return Err(refused(e));
                    }
                }
                me.inbox.borrow_mut().memory.rooms.walk().asked(chat);
            }
            (None, Some(page)) => {
                let (found, next) = me.dialogs(page).await.map_err(refused)?;
                let rooms = &mut me.inbox.borrow_mut().memory.rooms;
                let (mut likely, mut later) = (Vec::new(), Vec::new());
                for about in found["chats"].as_array().into_iter().flatten().filter(|c| c["call_active"] == true) {
                    let Some(chat) = id_in(about) else { continue };
                    let is_likely = about["call_not_empty"] == true && rooms.of(chat).is_none();
                    if is_likely { likely.push(chat) } else { later.push(chat) }
                }
                let walk = rooms.walk();
                walk.likely.extend(likely);
                walk.later.extend(later);
                walk.turn(next);
            }
            (None, None) => return Ok(false),
        }
    }
    Err(0.0)
}
