// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

mod inbox;
pub mod kinds;
mod pattern;
pub mod rooms;
pub mod rules;
pub mod webhook;

pub use inbox::Inbox;

use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError, App};
use crate::constants::accounts::LONGEST_WAIT;
use crate::constants::telegram::{CHANNEL_BASE, TEST_SERVERS};
use crate::constants::updates::{AGAIN_MARK, AROUND_MARK, BOT, BOT_CHANNEL_LIMIT, CHANNEL_LIMIT, COMMON, COMPLETED_AT_ONCE, COMPLETED_WITHIN, LONGEST_READER_REST, MISSED, PLACE_LIMIT, POSITION_LOST, QUERY, RETRY_MAX, SHOW_REFUSED_AFTER, STATE_MARK, USUAL_UPDATES};
use crate::engine::network::book;
use crate::constants::methods::UNREADABLE;
use crate::engine::session::Event;
use crate::engine::pause;
use crate::methods::answers;
use crate::methods::params::{Files, Params};
use crate::shapes::message::may_change_quietly;
use crate::schema::Kind;
use crate::storage::Change;
use crate::utils::{self, log};
use crate::methods;
use inbox::{Held, Mark, Step, Wanted};
use rules::{Handler, Handlers};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use tokio::sync::mpsc;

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
        Event::KeyLost(key, why, is_sure) => me.key_lost(key, why, is_sure),
        Event::Updates(session, data) => {
            me.inbox.borrow_mut().heard = utils::now();
            match me.app.schema.read_readable(&Kind::Query, &data) {
                Ok(value) => take(me, value, me.pool().first_up() == Some(session), false),
                Err(e) => {
                    crate::warning!("[{}] An update cannot be read ({e}). Asking Telegram for it again.", me.id);
                    me.inbox.borrow_mut().line(COMMON).wanted = true;
                }
            }
        }
    }
}

fn look(me: &Rc<Account>) -> f64 {
    act(me);
    kinds::connection(me);
    let album = kinds::albums(me, utils::now());
    let (due, loose, rest) = me.inbox.borrow_mut().due(utils::now());
    for place in &due {
        crate::debug!("[{}] Asking Telegram for missed updates of {}.", me.id, named(*place));
    }
    for (place, steps) in loose {
        apply(me, place, steps);
    }
    expire(me);
    me.forget_old();
    me.tidy();
    me.learn_addresses();
    save(me);
    for place in due {
        tokio::task::spawn_local(catch_up(me.clone(), place));
    }
    act(me);
    rest.min(album).min(LONGEST_READER_REST)
}

fn named(place: i64) -> String {
    match place {
        COMMON => "all chats".into(),
        BOT => "the bot".into(),
        channel => format!("channel {}", -CHANNEL_BASE - channel),
    }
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
    if let Some(last) = value["seq"].as_i64() {
        me.inbox.borrow_mut().count(value["seq_start"].as_i64().unwrap_or(last), last);
    }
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
            if me.inbox.borrow().wants("raw_update") && !own {
                let (users, chats) = (value["users"].take(), value["chats"].take());
                value["updates"].as_array_mut().into_iter().flatten().for_each(|u| surround(u, &users, &chats));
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
            update[STATE_MARK] = chat.clone();
        }
    }
}

fn named_in(value: &Value, name: &str, ids: &mut HashSet<i64>) {
    match value {
        Value::Object(all) => all.iter().for_each(|(name, value)| named_in(value, name, ids)),
        Value::Array(all) => all.iter().for_each(|one| named_in(one, name, ids)),
        Value::Number(id) if name.ends_with("_id") || name.ends_with("_by") || name == "users" => ids.extend(id.as_i64()),
        _ => {}
    }
}

fn surround(update: &mut Value, users: &Value, chats: &Value) {
    let mut ids = HashSet::new();
    named_in(update, "", &mut ids);
    let those = |all: &Value| all.as_array().into_iter().flatten().filter(|one| one["id"].as_i64().is_some_and(|id| ids.contains(&id))).cloned().collect::<Vec<_>>();
    update[AROUND_MARK] = json!([those(users), those(chats)]);
}

pub fn alone(mut update: Value) -> Value {
    [STATE_MARK, AROUND_MARK].iter().for_each(|name| drop(update.as_object_mut().and_then(|u| u.remove(*name))));
    update
}

pub fn affected(me: &Account, channel: Option<i64>, answer: &Value) {
    if answer["pts"].is_i64() && answer["pts_count"].is_i64() {
        let place = channel.unwrap_or(COMMON);
        me.inbox.borrow_mut().mark(Mark::Pts(place, answer["pts"].as_i64().unwrap_or(0)));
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
    answers::told(me, &update);
    match update["_"].as_str() {
        Some("updateDcOptions") => book::learn_more(me.home() > TEST_SERVERS, &update["dc_options"]),
        Some("updateConfig") => book::ask_again(me.home() > TEST_SERVERS),
        Some("updateChatDefaultBannedRights") => me.learn_rights(&update),
        Some("updateGroupCall") => kinds::note_room(me, &update),
        _ => {}
    }
    if update["_"] == "updateChannelTooLong" {
        let mut inbox = me.inbox.borrow_mut();
        let since = inbox.since;
        let line = inbox.line(place_of(&update));
        if line.pts == 0 {
            line.pts = update["pts"].as_i64().map_or(0, |pts| (pts - 1).max(1));
        }
        line.wanted = true;
        if line.pts == 0 {
            line.unplaced = Some(since);
        }
        return;
    }
    if update[UNREADABLE] == true {
        let mut inbox = me.inbox.borrow_mut();
        let since = inbox.since;
        let line = inbox.line(place_of(&update));
        (line.wanted, line.unplaced) = (true, line.unplaced.or(Some(since)));
        return;
    }
    if update["_"] == "updatePtsChanged" {
        if !first {
            return;
        }
        crate::notice!("[{}] Telegram has numbered the updates anew. Asking for the position.", me.id);
        let mut inbox = me.inbox.borrow_mut();
        inbox.move_to(COMMON, 0);
        inbox.line(COMMON).wanted = true;
        return;
    }
    if me.is_bot && update["qts"].is_i64() {
        let ready = me.inbox.borrow_mut().feed(BOT, Step::of_bot(update, own));
        return apply(me, BOT, ready);
    }
    if let Some(id) = update["query_id"].as_i64().filter(|_| me.is_bot) {
        let query = Mark::Message(QUERY, id);
        let is_new = !me.inbox.borrow().is_own(&query);
        if is_new {
            me.inbox.borrow_mut().mark(query);
            report(me, COMMON, None, update);
        }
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
    let name = update["_"].as_str().unwrap_or("").to_string();
    crate::debug!("[{}] Telegram sent {name} {} of {}", me.id, pts.unwrap_or(0), named(place));
    let message = &update["message"];
    let id = message["id"].as_i64().filter(|_| name.starts_with("updateNew"));
    if let Some(id) = id.filter(|_| place > COMMON) {
        let mut inbox = me.inbox.borrow_mut();
        let line = inbox.line(place);
        line.newest = line.newest.max(id);
    }
    let marks: Vec<Mark> = pts.map(|p| Mark::Pts(place, p)).into_iter().chain(id.map(|i| Mark::Message(place, i))).collect();
    if message["out"] == true || pts.is_some() && name.starts_with("updateDelete") {
        let mut inbox = me.inbox.borrow_mut();
        if marks.iter().any(|m| inbox.is_own(m)) {
            crate::debug!("[{}] {name} comes from an own request and is not reported.", me.id);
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
    let [state, mut around, again] = [STATE_MARK, AROUND_MARK, AGAIN_MARK].map(|name| update.as_object_mut().and_then(|u| u.remove(name)).unwrap_or_default());
    if me.inbox.borrow().wants("raw") {
        push(me, "raw", &update);
    }
    if me.inbox.borrow().wants("raw_update") {
        let [users, chats] = [0, 1].map(|i| around.get_mut(i).map_or_else(|| json!([]), Value::take));
        let mut body = json!({ "users": users, "chats": chats });
        body["update"] = update;
        push(me, "raw_update", &body);
        update = body["update"].take();
    }
    let message = &update["message"];
    let kind = match name.as_str() {
        "updateNewMessage" | "updateNewChannelMessage" if message["post"] == true => "channel_post",
        "updateNewMessage" | "updateNewChannelMessage" => "message",
        "updateEditMessage" | "updateEditChannelMessage" if !me.is_bot && !message["edit_date"].is_i64() => return,
        "updateEditMessage" | "updateEditChannelMessage" if message["post"] == true => "edited_channel_post",
        "updateEditMessage" | "updateEditChannelMessage" => "edited_message",
        name => return kinds::others(me, name, &update, state),
    };
    let is_quiet = name.starts_with("updateEdit") && (again == true || message["edit_hide"] == true || !message["edit_date"].is_i64());
    let content = || me.inbox.borrow().recent.content(chat_id_of(&message["peer_id"])?, message["id"].as_i64()?);
    let before = if is_quiet { content() } else { None };
    let Some(mut body) = me.message(message) else {
        crate::debug!("[{}] {name} has no message that can be shown.", me.id);
        return;
    };
    if is_quiet {
        let is_same = if before.is_some() { before == content() } else { !may_change_quietly(&body, me.id) };
        if is_same {
            crate::debug!("[{}] {name} changes nothing in the message and is not reported.", me.id);
            return;
        }
        if before.is_none() {
            body["edit_unconfirmed"] = true.into();
        }
    }
    if kind == "message" || kind == "channel_post" {
        kinds::collect(me, &body);
    }
    if me.inbox.borrow().wants(kind) {
        push(me, kind, &body);
    } else {
        crate::debug!("[{}] {kind} is not among the wanted kinds of updates.", me.id);
    }
}

fn push(me: &Account, kind: &str, body: &Value) {
    let chat = body["chat"]["id"].as_i64().or(body["message"]["chat"]["id"].as_i64());
    if let Some(chat) = chat.filter(|_| me.is_bot) {
        let is_gone = |name: &str| body[name]["message_id"].as_i64().is_some_and(|id| me.inbox.borrow().recent.is_gone(chat, id));
        let missing = missing_in(kind, body).filter(|name| is_of_button(kind) || !is_gone(name));
        let handlers = me.inbox.borrow().handlers.clone();
        if let (Some(stub), Some((_, handlers))) = (missing, handlers) {
            if !handlers.may_want(me.id, kind, body, stub) {
                return crate::debug!("[{}] {kind} fits no handler. The message behind it is not fetched.", me.id);
            }
        }
        let mut inbox = me.inbox.borrow_mut();
        if let Some(line) = inbox.unfinished.get_mut(&chat) {
            return line.push_back((kind.to_string(), body.clone()));
        }
        if missing.is_some() {
            inbox.unfinished.insert(chat, [(kind.to_string(), body.clone())].into());
            inbox.begun.push(chat);
            return inbox.news.notify_one();
        }
    }
    if !rooms::waits(me, kind, body) {
        queue(me, kind, body);
    }
}

fn missing_in(kind: &str, body: &Value) -> Option<&'static str> {
    let is_stub = |message: &Value| message["date"] == 0;
    let is_apart = |message: &Value| message["business_connection_id"].is_string() || message["ephemeral_message_id"].is_i64();
    match kind {
        _ if is_apart(body) || is_apart(&body["message"]) => None,
        "callback_query" if is_stub(&body["message"]) || is_stub(&body["message"]["reply_to_message"]) => Some("message"),
        kind if USUAL_UPDATES.contains(&kind) => ["reply_to_message", "pinned_message"].into_iter().find(|name| is_stub(&body[*name])),
        _ => None,
    }
}

fn is_of_button(kind: &str) -> bool {
    kind == "callback_query"
}

async fn complete(me: &Rc<Account>, chat: i64, all: &mut [(String, Value)]) -> Result<(), ApiError> {
    let mut wanted = Vec::new();
    for (kind, body) in all.iter().filter(|(kind, body)| missing_in(kind, body).is_some()) {
        if is_of_button(kind) {
            let id = &body["message"]["message_id"];
            wanted.push(json!({ "_": "inputMessageReplyTo", "id": id }));
            wanted.push(json!({ "_": "inputMessageCallbackQuery", "id": id, "query_id": body["id"] }));
        } else {
            wanted.push(json!({ "_": "inputMessageReplyTo", "id": body["message_id"] }));
        }
    }
    if wanted.is_empty() {
        return Ok(());
    }
    let answer = match chat < -CHANNEL_BASE {
        true => me.call_within("channels.getMessages", &json!({ "channel": chat, "id": wanted }), COMPLETED_WITHIN).await?,
        false => me.call_within("messages.getMessages", &json!({ "id": wanted }), COMPLETED_WITHIN).await?,
    };
    let messages = || answer["messages"].as_array().into_iter().flatten();
    let found = |id: &Value| messages().find(|m| m["id"] == *id && m["_"] != "messageEmpty");
    for (kind, body) in all {
        let Some(name) = missing_in(kind, body) else { continue };
        if is_of_button(kind) {
            let id = body["message"]["message_id"].clone();
            messages().filter(|m| m["id"] != id).for_each(|m| drop(me.message(m)));
            if let Some(message) = found(&id).and_then(|m| me.message(m)) {
                body["message"] = message;
            }
        } else if let Some(mut message) = found(&body[name]["message_id"]).and_then(|m| me.message(m)) {
            message.as_object_mut().map(|m| m.remove("reply_to_message"));
            body[name] = message;
        } else if let Some(id) = body[name]["message_id"].as_i64() {
            me.inbox.borrow_mut().recent.is_missing(chat, id);
        }
    }
    Ok(())
}

async fn finish_line(me: Rc<Account>, chat: i64) {
    loop {
        let mut next: Vec<(String, Value)> = match me.inbox.borrow_mut().unfinished.get_mut(&chat) {
            Some(line) => {
                let is_single = line.front().is_some_and(|(kind, _)| is_of_button(kind));
                let more = line.iter().take(COMPLETED_AT_ONCE).take_while(|(kind, _)| !is_of_button(kind)).count();
                line.drain(..if is_single { 1 } else { more }).collect()
            }
            None => Vec::new(),
        };
        if next.is_empty() {
            break;
        }
        if let Err(e) = complete(&me, chat, &mut next).await {
            let is_gone = e.raw.contains("MESSAGE_IDS_EMPTY");
            crate::log_at!(if is_gone { log::DEBUG } else { log::NOTICE }, "[{}] The message behind an update cannot be fetched: {}", me.id, e.text);
        }
        for (kind, body) in &next {
            queue(&me, kind, body);
        }
    }
    let mut inbox = me.inbox.borrow_mut();
    inbox.unfinished.remove(&chat);
    inbox.acting -= 1;
    drop(inbox);
    save(&me);
    me.inbox.borrow().news.notify_one();
}

fn queue(me: &Account, kind: &str, body: &Value) {
    if me.meter.blocked.get() || me.app.disk_is_full.get() {
        crate::debug!("[{}] {kind} is dropped because {}.", me.id, if me.meter.blocked.get() { "the account is blocked" } else { "the disk is full" });
        return;
    }
    let handlers = me.inbox.borrow().handlers.clone();
    let mut told = None;
    if let Some((number, handlers)) = handlers {
        let found = handlers.sort(me.id, kind, body);
        crate::debug!("[{}] {kind} fits {} handlers inside the program and {} of the client.", me.id, found.act.len(), found.told.len());
        plan(me, found.act, body);
        if found.told.is_empty() {
            return;
        }
        told = Some((number, found.told.into()));
    }
    let mut inbox = me.inbox.borrow_mut();
    if let Some((id, date, text)) = inbox.push(kind, body, told) {
        crate::debug!("[{}] {kind} is update {id} with {} bytes; {} are waiting.", me.id, text.len(), inbox.waiting());
        inbox.pending.push(Change::Update(id, date, text));
    } else if inbox.complain() {
        let (waiting, dropped) = (inbox.waiting(), inbox.dropped());
        crate::warning!("[{}] {waiting} updates are waiting, and nobody collects them. New ones are dropped until there is room ({dropped} since the start).", me.id);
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
    let begun = std::mem::take(&mut me.inbox.borrow_mut().begun);
    for chat in begun {
        me.inbox.borrow_mut().acting += 1;
        tokio::task::spawn_local(finish_line(me.clone(), chat));
    }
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
        if done.is_ok() {
            crate::debug!("[{}] {} of handler {} is done.", me.id, action.method, handler.id);
        }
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
        crate::debug!("[{}] Updates that nobody collected in time are removed; {} are left.", me.id, inbox.waiting());
        inbox.pending.push(Change::Confirmed(oldest));
    }
    if let Some(count) = inbox.expired() {
        crate::info!("[{}] {count} updates were not collected in time and are gone; {} are waiting. This is told once an hour.", me.id, inbox.waiting());
    }
}

pub fn save(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    let mut all = std::mem::take(&mut inbox.pending);
    all.extend(inbox.moved().into_iter().map(|(channel, position)| Change::Channel(channel, position)));
    all.extend(inbox.changed().map(Change::State));
    all.extend(inbox.memory.rooms.changes());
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
    let began = utils::now();
    let result = if place == COMMON { common(&me).await } else { channel(&me, place).await };
    let failed = result.as_ref().err().map(|e| (e.wait as f64, e.wait > 0 || e.text.contains("Telegram answered") || e.is_unreadable()));
    let (ready, fails) = me.inbox.borrow_mut().caught_up(place, began, failed, RETRY_MAX);
    let of_bot = if place == COMMON { me.inbox.borrow_mut().caught_up(BOT, began, failed, RETRY_MAX).0 } else { Vec::new() };
    let took = (utils::now() - began) * 1000.0;
    if let Ok(count) = &result {
        crate::log_at!(if *count > 0 && place == COMMON { log::INFO } else { log::DEBUG }, "[{}] {count} missed updates of {} came in {took:.0} ms.", me.id, named(place));
    }
    if let Err(e) = result {
        let place = named(place);
        crate::debug!("[{}] Missed updates of {place} cannot be fetched (try {fails}): {}", me.id, e.text);
        if fails > 1 && fails.is_power_of_two() && !me.closed.get() && me.gone.borrow().is_none() {
            crate::warning!("[{}] Missed updates of {place} cannot be fetched ({}). Trying again.", me.id, utils::unended(&e.text));
        }
    }
    apply(&me, place, ready);
    apply(&me, BOT, of_bot);
    save(&me);
    me.inbox.borrow().news.notify_one();
}

fn whole_number(value: &Value) -> i64 {
    value.as_i64().unwrap_or(0)
}

async fn common(me: &Rc<Account>) -> Result<usize, ApiError> {
    let mut count = 0;
    loop {
        let (pts, qts, date) = me.inbox.borrow_mut().position();
        if pts == 0 || date == 0 {
            let state = me.call("updates.getState", &json!({})).await?;
            let early = [(COMMON, "pts", 0), (BOT, "qts", 1)].map(|(place, name, more)| (place, me.inbox.borrow_mut().take_early(place, whole_number(&state[name]) + more)));
            me.inbox.borrow_mut().set_position(&state, true);
            for (place, steps) in early {
                apply(me, place, steps);
            }
            me.inbox.borrow_mut().skipped();
            me.load_dialogs().await?;
            save(me);
            return Ok(0);
        }
        let mut answer = match me.call("updates.getDifference", &json!({ "pts": pts, "qts": qts, "date": date })).await {
            Err(e) if POSITION_LOST.iter().any(|name| e.text.contains(name)) => {
                crate::error!("[{}] Telegram no longer knows the position in the updates. Starting from the newest one.", me.id);
                me.inbox.borrow_mut().move_to(COMMON, 0);
                continue;
            }
            other => other?,
        };
        if me.closed.get() {
            return Ok(count);
        }
        if me.inbox.borrow_mut().position().0 == 0 {
            continue;
        }
        let kind = answer["_"].as_str().unwrap_or("").to_string();
        match kind.as_str() {
            "updates.difference" | "updates.differenceSlice" => {
                let state = answer[if kind == "updates.difference" { "state" } else { "intermediate_state" }].take();
                count += missed(me, COMMON, (pts, whole_number(&state["pts"])), &mut answer).0;
                me.inbox.borrow_mut().set_position(&state, kind == "updates.difference");
            }
            "updates.differenceTooLong" => {
                crate::warning!("[{}] Too many updates were missed. Telegram skips some of them.", me.id);
                let next = whole_number(&answer["pts"]);
                tell_missed(me, COMMON, &[]);
                count += missed(me, COMMON, (pts, next), &mut answer).0;
                me.inbox.borrow_mut().fetched(COMMON, next, false);
            }
            _ => {
                let mut inbox = me.inbox.borrow_mut();
                inbox.fetched(COMMON, pts, true);
                let last = whole_number(&answer["seq"]);
                inbox.count_from(last);
            }
        }
        save(me);
        if kind != "updates.differenceSlice" && kind != "updates.differenceTooLong" {
            me.inbox.borrow_mut().skipped();
            return Ok(count);
        }
    }
}

fn tell_missed(me: &Account, place: i64, messages: &[Value]) {
    if me.inbox.borrow().is_skipping() || !me.inbox.borrow().wants(MISSED) {
        return;
    }
    let mut out = json!({ "date": utils::wall() as i64 });
    if place != COMMON {
        out["chat"] = me.peers.borrow().chat(-CHANNEL_BASE - place);
        let newest = me.inbox.borrow_mut().line(place).newest;
        if newest > 0 {
            out["after_message_id"] = newest.into();
        }
        if let Some(message) = messages.first() {
            out["before_message_id"] = message["id"].clone();
        }
    }
    push(me, MISSED, &out);
}

fn is_same(one: &Value, other: &Value) -> bool {
    one["id"] == other["id"] && one["peer_id"] == other["peer_id"]
}

fn with_held(me: &Account, place: i64, (from, to): (i64, i64), answer: &mut Value) -> (bool, bool) {
    let mut lists = ["new_messages", "other_updates"].map(|name| match answer[name].take() {
        Value::Array(all) => all,
        _ => Vec::new(),
    });
    let (held, count) = me.inbox.borrow().held_in(place, from, to);
    let named = |update: &Value, start: &str| update["_"].as_str().is_some_and(|name| name.starts_with(start));
    let edits = |all: &[Value], message: &Value| all.iter().any(|u| named(u, "updateEdit") && is_same(&u["message"], message));
    let is_told = |mark: Mark| me.inbox.borrow().is_own(&mark);
    let [news, others] = &mut lists;
    let mut is_unseen = others.iter().any(|u| !held.iter().any(|h| h["pts"] == u["pts"]) && !is_told(Mark::Pts(place, whole_number(&u["pts"]))));
    let (mut later, mut current) = (Vec::new(), Vec::new());
    for message in news.iter_mut() {
        let original = held.iter().find(|u| named(u, "updateNew") && is_same(&u["message"], message));
        let was_told = original.is_none() && is_told(Mark::Message(place, whole_number(&message["id"])));
        is_unseen |= original.is_none() && !was_told;
        if message["edit_date"].is_i64() {
            current.push(json!({ "id": message["id"], "peer_id": message["peer_id"] }));
            let is_changed = original.is_some_and(|u| u["message"]["edit_date"] != message["edit_date"]);
            if (is_changed || was_told && message["out"] != true) && !edits(others, message) {
                let name = if place == COMMON { "updateEditMessage" } else { "updateEditChannelMessage" };
                let mut update = json!({ "_": name, "message": message.clone() });
                if was_told {
                    update[AGAIN_MARK] = true.into();
                }
                later.push(update);
            }
        }
        if let Some(original) = original {
            *message = original["message"].clone();
        }
    }
    for update in &held {
        if named(update, "updateNew") && update["message"].is_object() && !news.iter().any(|m| is_same(m, &update["message"])) {
            let at = news.iter().position(|m| whole_number(&m["id"]) > whole_number(&update["message"]["id"])).unwrap_or(news.len());
            news.insert(at, update["message"].clone());
        } else if named(update, "updateEdit") && !edits(others, &update["message"]) && !current.iter().any(|m| is_same(m, &update["message"])) {
            later.push(update.clone());
        }
    }
    others.extend(later);
    let [news, others] = lists;
    (answer["new_messages"], answer["other_updates"]) = (news.into(), others.into());
    (is_unseen, count < to - from)
}

fn missed(me: &Rc<Account>, place: i64, between: (i64, i64), answer: &mut Value) -> (usize, bool, bool) {
    if me.inbox.borrow().is_skipping() {
        return (0, false, false);
    }
    let (is_unseen, has_hole) = with_held(me, place, between, answer);
    let (users, chats) = (answer["users"].take(), answer["chats"].take());
    let is_wanted = me.inbox.borrow().wants("raw_update");
    let whole = |mut update: Value| {
        if is_wanted {
            surround(&mut update, &users, &chats);
        }
        update
    };
    let count = ["new_messages", "other_updates"].iter().filter_map(|name| answer[*name].as_array()).map(Vec::len).sum();
    if let Value::Array(messages) = answer["new_messages"].take() {
        for message in messages {
            let channel = chat_id_of(&message["peer_id"]).is_some_and(|id| id < -CHANNEL_BASE);
            let name = if channel { "updateNewChannelMessage" } else { "updateNewMessage" };
            report(me, place, None, whole(json!({ "_": name, "message": message })));
        }
    }
    if let Value::Array(updates) = answer["other_updates"].take() {
        for update in updates.into_iter().filter(|u| u[UNREADABLE] != true || u["message"]["date"].is_i64()).map(whole) {
            let there = place_of(&update);
            if update["_"] == "updateChannelTooLong" || there != place && update["pts_count"].is_i64() || me.is_bot && update["query_id"].is_i64() && !update["qts"].is_i64() {
                one(me, update, true, false);
            } else {
                let pts = update["pts"].as_i64().filter(|_| update["pts_count"].is_i64());
                report(me, there, pts, update);
            }
        }
    }
    (count, is_unseen, has_hole)
}

async fn found_place(me: &Rc<Account>, place: i64) -> Result<bool, ApiError> {
    let whole = match me.call("channels.getFullChannel", &json!({ "channel": -CHANNEL_BASE - place })).await {
        Err(e) if e.code == 400 || e.code == 403 => {
            crate::debug!("[{}] The position of channel {} cannot be fetched: {}", me.id, -CHANNEL_BASE - place, e.text);
            me.inbox.borrow_mut().line(place).unplaced = None;
            return Ok(false);
        }
        other => other?,
    };
    let newest = whole_number(&whole["full_chat"]["pts"]);
    me.inbox.borrow_mut().move_to(place, (newest - i64::from(CHANNEL_LIMIT)).max(1));
    Ok(newest > 0)
}

async fn channel(me: &Rc<Account>, place: i64) -> Result<usize, ApiError> {
    let mut count = 0;
    let (unplaced, was_ahead) = {
        let mut inbox = me.inbox.borrow_mut();
        let line = inbox.line(place);
        (line.unplaced.filter(|_| line.pts == 0), line.is_ahead())
    };
    if unplaced.is_some() && !found_place(me, place).await? {
        return Ok(0);
    }
    me.inbox.borrow_mut().line(place).unplaced = None;
    loop {
        let pts = me.inbox.borrow_mut().line(place).fetched_to();
        if pts == 0 {
            return Ok(count);
        }
        let ask = json!({ "channel": -CHANNEL_BASE - place, "filter": { "_": "channelMessagesFilterEmpty" }, "pts": pts, "limit": if me.is_bot { BOT_CHANNEL_LIMIT } else { CHANNEL_LIMIT } });
        let mut answer = match me.call("updates.getChannelDifference", &ask).await {
            Err(e) if e.code == 400 || e.code == 403 => {
                crate::notice!("[{}] Channel {} gives no missed updates: {}", me.id, -CHANNEL_BASE - place, e.text);
                me.inbox.borrow_mut().move_to(place, 0);
                return Ok(count);
            }
            other => other?,
        };
        if me.closed.get() || me.inbox.borrow_mut().line(place).fetched_to() == 0 {
            return Ok(count);
        }
        let is_too_long = answer["_"] == "updates.channelDifferenceTooLong";
        let next = whole_number(if is_too_long { &answer["dialog"]["pts"] } else { &answer["pts"] });
        if is_too_long || unplaced.is_some() {
            let name = if is_too_long { "messages" } else { "new_messages" };
            let (newest, since) = {
                let mut inbox = me.inbox.borrow_mut();
                (inbox.line(place).newest, unplaced.unwrap_or(inbox.since))
            };
            let mut messages = answer[name].take().as_array_mut().map(std::mem::take).unwrap_or_default();
            let since = since - i64::from(!is_too_long);
            messages.retain(|m| m["_"] != "messageEmpty" && if newest > 0 { whole_number(&m["id"]) > newest } else { whole_number(&m["date"]) > since });
            messages.sort_by_key(|m| whole_number(&m["id"]));
            if is_too_long {
                crate::warning!("[{}] Too many updates of channel {} were missed. Telegram skips some of them and gives the newest {} messages.", me.id, -CHANNEL_BASE - place, messages.len());
                tell_missed(me, place, &messages);
            }
            (answer["new_messages"], answer["other_updates"]) = (messages.into(), Value::Null);
        }
        let (more, is_unseen, has_hole) = missed(me, place, (pts, next), &mut answer);
        count += more;
        let last = answer["final"] == true || next <= pts;
        let mut inbox = me.inbox.borrow_mut();
        let line = inbox.line(place);
        line.sparse = me.is_bot && !is_unseen && (line.sparse || has_hole && !was_ahead);
        inbox.fetched(place, next, last);
        if last {
            inbox.looked(place, answer["timeout"].as_f64());
        }
        drop(inbox);
        save(me);
        if last {
            return Ok(count);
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
            read.ok_or_else(|| ApiError::new(500, "Internal Server Error: the waiting updates cannot be read from the disk."))?.into_iter().collect()
        }
    };
    let mut out = Vec::with_capacity(wanted.len());
    for (id, text) in wanted {
        if let Some(text) = text.or_else(|| found.remove(&id)) {
            out.push((id, text));
        } else if me.inbox.borrow_mut().delivered(id) {
            crate::error!("[{}] The waiting update {id} is damaged and left out.", me.id);
            me.inbox.borrow_mut().pending.push(Change::Delivered(id));
        }
    }
    Ok(out)
}

pub fn hook_is_set() -> ApiError {
    ApiError::new(409, "Conflict: can't use getUpdates method while webhook is active; use deleteWebhook to delete the webhook first")
}

pub fn skip(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    let next = inbox.skip();
    inbox.pending.push(Change::Confirmed(next));
}

pub async fn placed(me: &Account) {
    let end = utils::now() + PLACE_LIMIT;
    let wake = me.inbox.borrow().wake.clone();
    loop {
        let woken = wake.notified();
        tokio::pin!(woken);
        woken.as_mut().enable();
        let left = end - utils::now();
        if me.inbox.borrow_mut().is_placed() || me.closed.get() || me.gone.borrow().is_some() || left <= 0.0 {
            return;
        }
        tokio::select! {
            _ = woken => {}
            _ = pause(left.min(1.0)) => {}
        }
    }
}

pub fn end_reading(me: &Account) {
    let mut inbox = me.inbox.borrow_mut();
    inbox.reader += 1;
    inbox.wake.notify_waiters();
}

pub async fn next(me: &Account, offset: i64, limit: usize, timeout: f64, allowed: Option<Vec<String>>, at_once: bool) -> Result<(i64, Vec<(i64, String)>), ApiError> {
    let end = utils::now() + timeout.clamp(0.0, LONGEST_WAIT);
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
        let left = end - utils::now();
        let refused = me.refusal().filter(|(time, _)| count == 0 && left <= 0.0 && *time > SHOW_REFUSED_AFTER);
        if let Some((_, why)) = refused {
            return Err(ApiError::new(503, format!("Service Unavailable: {why}")));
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
            return Err(ApiError::new(401, "Unauthorized: the account was logged out."));
        }
        if me.meter.blocked.get() {
            return Err(ApiError::new(403, "Forbidden: this account was blocked by the administrator of this server."));
        }
        tokio::select! {
            _ = woken => {}
            _ = pause(left) => {}
        }
    }
}
