// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

mod inbox;
pub mod kinds;
mod pattern;
pub mod rules;
pub mod webhook;

pub use inbox::Inbox;

use crate::accounts::peers::{chat_id_of, CHANNEL_BASE};
use crate::accounts::{Account, ApiError, App};
use crate::engine::pause;
use crate::methods::{self, Files, Params};
use crate::engine::session::Event;
use crate::store::Change;
use crate::util;
use inbox::{Held, Mark, Step, Wanted, COMMON};
use rules::{Handler, Handlers};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::mpsc;

const LONGEST_REST: f64 = 1.0;
const LONGEST_WAIT: f64 = 50.0;
const CHANNEL_LIMIT: i32 = 100;
const RETRY_MAX: f64 = 5.0;
const SHOW_REFUSED_AFTER: f64 = 5.0;
const STATE: &str = " state";

pub async fn run(me: Rc<Account>, mut events: mpsc::UnboundedReceiver<Event>) {
    while !me.closed.get() {
        let rest = look(&me);
        let news = me.inbox.borrow().news.clone();
        tokio::select! {
            event = events.recv() => match event {
                Some(event) => on_event(&me, event),
                None => return,
            },
            _ = news.notified() => {}
            _ = pause(rest) => {}
        }
    }
}

fn on_event(me: &Rc<Account>, event: Event) {
    match event {
        Event::Up => {
            me.is_up();
            me.inbox.borrow_mut().line(COMMON).wanted = true;
        }
        Event::KeyLost(key, why) => me.key_lost(key, why),
        Event::Updates(session, data) => {
            me.inbox.borrow_mut().heard = util::now();
            match me.app.schema.read_object(&data) {
                Ok(value) => take(me, value, me.pool().first_up() == Some(session), false),
                Err(e) => {
                    crate::warning!("[{}] an update cannot be read ({e}), asking Telegram for it again", me.id);
                    me.inbox.borrow_mut().line(COMMON).wanted = true;
                }
            }
        }
    }
}

fn look(me: &Rc<Account>) -> f64 {
    act(me);
    kinds::connection(me);
    let album = kinds::albums(me, util::now());
    let (due, loose, rest) = me.inbox.borrow_mut().due(util::now());
    for (place, steps) in loose {
        apply(me, place, steps);
    }
    expire(me);
    me.forget_old();
    save(me);
    for place in due {
        tokio::task::spawn_local(catch_up(me.clone(), place));
    }
    act(me);
    rest.min(album).min(LONGEST_REST)
}

fn place_of(update: &Value) -> i64 {
    let ids = [&update["channel_id"], &update["message"]["peer_id"]["channel_id"], &update["peer"]["channel_id"]];
    ids.iter().find_map(|id| id.as_i64()).unwrap_or(COMMON)
}

fn whole_message(short: &mut Value, me: i64) -> Value {
    let mut message = short.take();
    let mine = message["out"] == true;
    let peer = match message["chat_id"].as_i64() {
        Some(chat) => json!({ "_": "peerChat", "chat_id": chat }),
        None => json!({ "_": "peerUser", "user_id": message["user_id"] }),
    };
    let from = if mine { me } else { message["from_id"].as_i64().or(message["user_id"].as_i64()).unwrap_or(0) };
    let (pts, count) = (message["pts"].take(), message["pts_count"].take());
    message["_"] = "message".into();
    message["from_id"] = json!({ "_": "peerUser", "user_id": from });
    message["peer_id"] = peer;
    json!({ "_": "updateNewMessage", "message": message, "pts": pts, "pts_count": count })
}

pub fn take(me: &Account, mut value: Value, first: bool, own: bool) {
    match value["_"].as_str().unwrap_or("") {
        "updatesTooLong" => me.inbox.borrow_mut().line(COMMON).wanted = true,
        "updateShort" => one(me, value["update"].take(), first, own),
        "updateShortMessage" | "updateShortChatMessage" => {
            one(me, whole_message(&mut value, me.id), first, own);
        }
        "updateShortSentMessage" => {
            let mut inbox = me.inbox.borrow_mut();
            if let Some(id) = value["id"].as_i64() {
                inbox.mark(Mark::Message(COMMON, id));
            }
            let ready = inbox.feed(COMMON, Step::new(&value, true));
            drop(inbox);
            apply(me, COMMON, ready);
        }
        "updates" | "updatesCombined" => {
            me.learn_from(&value);
            if me.inbox.borrow().wants("chat_updated") {
                note_chats(&mut value);
            }
            if let Value::Array(all) = value["updates"].take() {
                if own {
                    all.iter().for_each(|u| mark(me, u));
                }
                all.into_iter().for_each(|u| one(me, u, first, own));
            }
        }
        _ => {}
    }
    save(me);
}

fn note_chats(value: &mut Value) {
    let chats = value["chats"].clone();
    for update in value["updates"].as_array_mut().into_iter().flatten() {
        let id = match update["_"].as_str() {
            Some("updateChannel") => update["channel_id"].clone(),
            Some("updateChat") => update["chat_id"].clone(),
            _ => continue,
        };
        if let Some(chat) = chats.as_array().and_then(|all| all.iter().find(|c| c["id"] == id)) {
            update[STATE] = chat.clone();
        }
    }
}

pub fn affected(me: &Account, channel: Option<i64>, answer: &Value) {
    if answer["pts"].is_i64() && answer["pts_count"].is_i64() {
        let place = channel.unwrap_or(COMMON);
        let ready = me.inbox.borrow_mut().feed(place, Step::new(answer, true));
        apply(me, place, ready);
        save(me);
    }
}

fn mark(me: &Account, update: &Value) {
    let place = place_of(update);
    let mut inbox = me.inbox.borrow_mut();
    if let Some(pts) = update["pts"].as_i64().filter(|_| update["pts_count"].is_i64()) {
        inbox.mark(Mark::Pts(place, pts));
    }
    if ["updateNewMessage", "updateNewChannelMessage"].iter().any(|n| update["_"] == *n) {
        inbox.mark(Mark::Message(place, update["message"]["id"].as_i64().unwrap_or(0)));
    }
}

fn one(me: &Account, update: Value, first: bool, own: bool) {
    if update["_"] == "updateChannelTooLong" {
        let mut inbox = me.inbox.borrow_mut();
        let line = inbox.line(place_of(&update));
        if line.pts == 0 {
            line.pts = update["pts"].as_i64().map_or(0, |pts| (pts - 1).max(1));
        }
        line.wanted = line.pts > 0;
        return;
    }
    if update["pts"].is_i64() && update["pts_count"].is_i64() {
        let place = place_of(&update);
        let mut step = Step::new(&update, own);
        step.strange = !own && update["message"].is_object() && !me.peers.borrow().knows_all_in(&update["message"]);
        step.update = Some(update);
        let ready = me.inbox.borrow_mut().feed(place, step);
        apply(me, place, ready);
    } else if first && !own {
        report(me, COMMON, None, update);
    }
}

fn apply(me: &Account, place: i64, steps: Vec<Step>) {
    for step in steps {
        if let Some(update) = step.update.filter(|_| !step.own) {
            report(me, place, Some(step.pts), update);
        }
    }
}

fn report(me: &Account, place: i64, pts: Option<i64>, update: Value) {
    tell(me, place, pts, update, false);
}

fn tell(me: &Account, place: i64, pts: Option<i64>, mut update: Value, held: bool) {
    let state = update.as_object_mut().and_then(|u| u.remove(STATE)).unwrap_or_default();
    let name = update["_"].as_str().unwrap_or("").to_string();
    let message = &update["message"];
    let id = message["id"].as_i64().filter(|_| name.starts_with("updateNew"));
    let marks: Vec<Mark> = pts.map(|p| Mark::Pts(place, p)).into_iter().chain(id.map(|i| Mark::Message(place, i))).collect();
    if message["out"] == true {
        let mut inbox = me.inbox.borrow_mut();
        if marks.iter().any(|m| inbox.is_own(m)) {
            return;
        }
        if let Some(before) = inbox.open_calls().filter(|_| !held) {
            inbox.held.push(Held { before, place, pts, update });
            return;
        }
    }
    if me.inbox.borrow().is_behind(place) {
        let mut inbox = me.inbox.borrow_mut();
        if marks.iter().any(|m| inbox.is_own(m)) {
            return;
        }
        marks.into_iter().for_each(|m| inbox.mark(m));
    }
    if me.inbox.borrow().wants("raw") {
        push(me, "raw", &update);
    }
    let kind = match name.as_str() {
        "updateNewMessage" | "updateNewChannelMessage" if message["post"] == true => "channel_post",
        "updateNewMessage" | "updateNewChannelMessage" => "message",
        "updateEditMessage" | "updateEditChannelMessage" if message["edit_hide"] == true || !message["edit_date"].is_i64() => return,
        "updateEditMessage" | "updateEditChannelMessage" if message["post"] == true => "edited_channel_post",
        "updateEditMessage" | "updateEditChannelMessage" => "edited_message",
        name => return kinds::others(me, name, &update, state),
    };
    let Some(body) = me.message(message) else { return };
    if kind == "message" || kind == "channel_post" {
        kinds::collect(me, &body);
    }
    if me.inbox.borrow().wants(kind) {
        push(me, kind, &body);
    }
}

fn push(me: &Account, kind: &str, body: &Value) {
    if me.meter.blocked.get() || me.app.disk_is_full.get() {
        return;
    }
    let handlers = me.inbox.borrow().handlers.clone();
    let mut told = None;
    if let Some((number, handlers)) = handlers {
        let found = handlers.sort(me.id, kind, body);
        plan(me, found.act, body);
        if found.told.is_empty() {
            return;
        }
        told = Some((number, found.told.into()));
    }
    let mut inbox = me.inbox.borrow_mut();
    if let Some((id, date, text)) = inbox.push(kind, body, told) {
        inbox.pending.push(Change::Update(id, date, text));
    } else if inbox.complain() {
        let (waiting, dropped) = (inbox.waiting(), inbox.dropped());
        crate::warning!("[{}] {waiting} updates are waiting and nobody collects them, new ones are dropped until there is room ({dropped} since the start)", me.id);
    }
}

fn plan(me: &Account, handlers: Vec<Rc<Handler>>, body: &Value) {
    if !handlers.is_empty() {
        let mut inbox = me.inbox.borrow_mut();
        inbox.acts.extend(handlers.into_iter().map(|handler| (handler, body.clone())));
        inbox.news.notify_one();
    }
}

fn act(me: &Rc<Account>) {
    let all = std::mem::take(&mut me.inbox.borrow_mut().acts);
    let Some((_, handlers)) = me.inbox.borrow().handlers.clone().filter(|_| !all.is_empty()) else { return };
    for (handler, body) in all {
        let (me, handlers) = (me.clone(), handlers.clone());
        me.inbox.borrow_mut().acting += 1;
        tokio::task::spawn_local(async move {
            carry_out(&me, &handlers, &handler, body).await;
            me.inbox.borrow_mut().acting -= 1;
        });
    }
}

pub fn finish(me: &Rc<Account>) {
    kinds::albums(me, f64::INFINITY);
    act(me);
}

pub async fn carry_out(me: &Rc<Account>, handlers: &Handlers, handler: &Handler, body: Value) {
    for action in &handler.actions {
        let done = loop {
            let params = Params { all: action.ready(&body), files: Files::default() };
            let done = match me.enter() {
                Ok(_pass) => methods::run(me, &action.method, params).await,
                Err(e) => Err(e),
            };
            match done {
                Err(e) if e.wait > 0 && e.wait as f64 <= handlers.patience => pause(e.wait as f64).await,
                other => break other,
            }
        };
        if let Err(e) = done {
            crate::notice!("[{}] {} of handler {} failed: {}", me.id, action.method, handler.id, e.text);
            (handlers.failed)(&ApiError { text: format!("{} of a handler failed: {}", action.method, e.text), ..e });
            return;
        }
    }
}

pub fn told(me: &Account, id: i64, update: &str) -> Vec<i64> {
    let Some((number, handlers)) = me.inbox.borrow().handlers.clone() else { return Vec::new() };
    if let Some(told) = me.inbox.borrow().told(id, number) {
        return told.to_vec();
    }
    let Ok(Value::Object(whole)) = serde_json::from_str(update) else { return Vec::new() };
    let Some((kind, body)) = whole.iter().find(|(name, _)| *name != "update_id") else { return Vec::new() };
    let found = handlers.sort(me.id, kind, body);
    plan(me, found.act, body);
    found.told
}

fn expire(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    if inbox.expire() {
        let oldest = inbox.oldest();
        inbox.pending.push(Change::Confirmed(oldest));
    }
}

pub fn save(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    let mut all = std::mem::take(&mut inbox.pending);
    all.extend(inbox.moved().into_iter().map(|(channel, pts)| Change::Channel(channel, pts)));
    all.extend(inbox.changed().map(Change::State));
    if !all.is_empty() {
        me.store.save(Change::Together(all));
    }
}

pub async fn watch_store(app: Rc<App>, mut stored: mpsc::UnboundedReceiver<(i64, i64, bool)>) {
    while let Some((account, id, on_disk)) = stored.recv().await {
        if let Some(account) = app.accounts.borrow().values().find(|a| a.id == account) {
            account.inbox.borrow_mut().is_stored(id, on_disk);
        }
    }
}

pub struct Ticket<'a> {
    me: &'a Account,
    number: u64,
}

impl<'a> Ticket<'a> {
    pub fn new(me: &'a Account) -> Self {
        Ticket { me, number: me.inbox.borrow_mut().open_call() }
    }
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        let free = self.me.inbox.borrow_mut().close_call(self.number);
        for held in free {
            tell(self.me, held.place, held.pts, held.update, true);
        }
        save(self.me);
    }
}

async fn catch_up(me: Rc<Account>, place: i64) {
    let began = util::now();
    let result = if place == COMMON { common(&me).await } else { channel(&me, place).await };
    let failed = result.as_ref().err().map(|e| (e.wait as f64, e.wait > 0 || e.text.contains("Telegram answered")));
    let (ready, fails) = me.inbox.borrow_mut().caught_up(place, began, failed, RETRY_MAX);
    if let Err(e) = result {
        let place = if place == COMMON { "chats".to_string() } else { format!("channel {}", -CHANNEL_BASE - place) };
        if fails > 1 && fails.is_power_of_two() && !me.closed.get() && me.gone.borrow().is_none() {
            crate::warning!("[{}] missed updates of {place} cannot be fetched ({}), trying again", me.id, e.text);
        }
    }
    apply(&me, place, ready);
    save(&me);
    me.inbox.borrow().news.notify_one();
}

fn whole_number(value: &Value) -> i64 {
    value.as_i64().unwrap_or(0)
}

async fn common(me: &Rc<Account>) -> Result<(), ApiError> {
    loop {
        let (pts, qts, date) = me.inbox.borrow_mut().position();
        if pts == 0 {
            let state = me.call("updates.getState", &json!({})).await?;
            me.inbox.borrow_mut().set_position(&state, true);
            me.load_dialogs().await?;
            save(me);
            return Ok(());
        }
        let mut answer = match me.call("updates.getDifference", &json!({ "pts": pts, "qts": qts, "date": date })).await {
            Err(e) if e.text.contains("PERSISTENT_TIMESTAMP_INVALID") || e.text.contains("PERSISTENT_TIMESTAMP_EMPTY") => {
                crate::error!("[{}] Telegram no longer knows the position in the updates, starting from the newest one", me.id);
                me.inbox.borrow_mut().move_to(COMMON, 0);
                continue;
            }
            other => other?,
        };
        if me.closed.get() {
            return Ok(());
        }
        let kind = answer["_"].as_str().unwrap_or("").to_string();
        match kind.as_str() {
            "updates.difference" | "updates.differenceSlice" => {
                missed(me, COMMON, &mut answer);
                let state = answer[if kind == "updates.difference" { "state" } else { "intermediate_state" }].take();
                me.inbox.borrow_mut().set_position(&state, kind == "updates.difference");
            }
            "updates.differenceTooLong" => {
                crate::warning!("[{}] too many updates were missed, Telegram skips some of them", me.id);
                me.inbox.borrow_mut().fetched(COMMON, whole_number(&answer["pts"]), false);
            }
            _ => me.inbox.borrow_mut().fetched(COMMON, pts, true),
        }
        save(me);
        if kind != "updates.differenceSlice" && kind != "updates.differenceTooLong" {
            return Ok(());
        }
    }
}

fn missed(me: &Rc<Account>, place: i64, answer: &mut Value) {
    if let Value::Array(messages) = answer["new_messages"].take() {
        for message in messages {
            let channel = chat_id_of(&message["peer_id"]).is_some_and(|id| id < -CHANNEL_BASE);
            let name = if channel { "updateNewChannelMessage" } else { "updateNewMessage" };
            report(me, place, None, json!({ "_": name, "message": message }));
        }
    }
    if let Value::Array(updates) = answer["other_updates"].take() {
        for update in updates {
            let there = place_of(&update);
            if update["_"] == "updateChannelTooLong" || there != place && update["pts_count"].is_i64() {
                one(me, update, true, false);
            } else {
                let pts = update["pts"].as_i64().filter(|_| update["pts_count"].is_i64());
                report(me, there, pts, update);
            }
        }
    }
}

async fn channel(me: &Rc<Account>, place: i64) -> Result<(), ApiError> {
    loop {
        let pts = me.inbox.borrow_mut().line(place).fetched_to();
        if pts == 0 {
            return Ok(());
        }
        let ask = json!({ "channel": -CHANNEL_BASE - place, "filter": { "_": "channelMessagesFilterEmpty" }, "pts": pts, "limit": CHANNEL_LIMIT });
        let mut answer = match me.call("updates.getChannelDifference", &ask).await {
            Err(e) if e.code == 400 || e.code == 403 => {
                crate::notice!("[{}] channel {} gives no missed updates: {}", me.id, -CHANNEL_BASE - place, e.text);
                me.inbox.borrow_mut().move_to(place, 0);
                return Ok(());
            }
            other => other?,
        };
        if me.closed.get() {
            return Ok(());
        }
        let next = if answer["_"] == "updates.channelDifferenceTooLong" {
            crate::warning!("[{}] too many updates of channel {} were missed, Telegram skips some of them", me.id, -CHANNEL_BASE - place);
            whole_number(&answer["dialog"]["pts"])
        } else {
            missed(me, place, &mut answer);
            whole_number(&answer["pts"])
        };
        let last = answer["final"] == true || next <= pts;
        me.inbox.borrow_mut().fetched(place, next, last);
        save(me);
        if last {
            return Ok(());
        }
    }
}

pub fn forget(me: &Account, offset: i64) {
    {
        let mut inbox = me.inbox.borrow_mut();
        if let Some(before) = inbox.confirm(offset) {
            inbox.pending.push(Change::Confirmed(before));
        }
    }
    save(me);
}

pub async fn texts(me: &Account, wanted: Vec<Wanted>) -> Result<Vec<(i64, String)>, ApiError> {
    let mut missing = wanted.iter().filter(|w| w.1.is_none()).map(|w| w.0);
    let mut found = match (missing.next(), missing.last()) {
        (None, _) => HashMap::new(),
        (Some(from), to) => {
            let read = me.store.read(from, to.unwrap_or(from)).await;
            read.ok_or_else(|| ApiError::new(500, "Internal Server Error: the waiting updates cannot be read from the disk"))?.into_iter().collect()
        }
    };
    let mut out = Vec::with_capacity(wanted.len());
    for (id, text) in wanted {
        if let Some(text) = text.or_else(|| found.remove(&id)) {
            out.push((id, text));
        } else if me.inbox.borrow_mut().delivered(id) {
            crate::error!("[{}] the waiting update {id} is damaged and left out", me.id);
            me.inbox.borrow_mut().pending.push(Change::Delivered(id));
        }
    }
    Ok(out)
}

pub fn hook_is_set() -> ApiError {
    ApiError::new(409, "Conflict: can't use getUpdates method while webhook is active; use deleteWebhook to delete the webhook first")
}

pub fn end_reading(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    inbox.reader += 1;
    inbox.wake.notify_waiters();
}

pub async fn next(me: &Account, offset: i64, limit: usize, timeout: f64, allowed: Option<Vec<String>>, at_once: bool) -> Result<(i64, Vec<(i64, String)>), ApiError> {
    let end = util::now() + timeout.clamp(0.0, LONGEST_WAIT);
    let hooked = me.inbox.borrow().hook.is_some();
    let (wake, reader) = {
        let mut inbox = me.inbox.borrow_mut();
        if let Some(kinds) = allowed {
            inbox.allow(kinds);
        }
        inbox.reader += 1;
        inbox.at_once = at_once;
        (inbox.wake.clone(), inbox.reader)
    };
    wake.notify_waiters();
    if !hooked {
        forget(me, offset);
    }
    loop {
        let woken = wake.notified();
        tokio::pin!(woken);
        woken.as_mut().enable();
        if me.inbox.borrow().hook.is_some() {
            return Err(hook_is_set());
        }
        if me.inbox.borrow().reader != reader {
            return Err(ApiError::new(409, "Conflict: terminated by other getUpdates request; make sure that only one program reads the updates"));
        }
        let found = me.inbox.borrow().first(limit);
        let count = found.len();
        let left = end - util::now();
        let refused = me.refusal().filter(|(time, _)| count == 0 && left <= 0.0 && *time > SHOW_REFUSED_AFTER);
        if let Some((_, why)) = refused {
            return Err(ApiError::new(503, format!("Service Unavailable: Telegram refuses the login of this account: {why}")));
        }
        if count > 0 || left <= 0.0 {
            let last = found.last().map_or(offset - 1, |w| w.0);
            let found = texts(me, found).await?;
            if count > 0 && found.is_empty() {
                continue;
            }
            return Ok((last, found));
        }
        if me.closed.get() {
            return Err(ApiError::new(401, "Unauthorized: the account was logged out"));
        }
        if me.meter.blocked.get() {
            return Err(ApiError::new(403, "Forbidden: this account was blocked by the administrator of this server"));
        }
        tokio::select! {
            _ = woken => {}
            _ = pause(left) => {}
        }
    }
}
