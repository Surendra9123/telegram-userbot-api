// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::carry_out;
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::config::Limit;
use crate::constants::methods::{BIGGEST_KEPT_ANSWER, KEPT_ANSWERS, NOT_KEPT_STATUS, ONLY_READS, PLACES_CHANGED, SHARED_ANSWERS};
use crate::constants::updates::TELL_OF_CHANGES;
use crate::methods::params::Params;
use crate::updates::kinds::place;
use crate::utils::kept::Kept;
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::oneshot;

const NO_CHAT: i64 = 0;

type Done = Result<String, ApiError>;

struct Answer {
    chat: i64,
    text: Rc<str>,
}

#[derive(Default)]
pub struct Answers {
    kept: Kept<String, Answer>,
    asking: HashMap<String, Vec<oneshot::Sender<Done>>>,
    changes: u64,
}

struct Asker<'a> {
    me: &'a Account,
    key: &'a str,
}

impl Drop for Asker<'_> {
    fn drop(&mut self) {
        self.me.answers.borrow_mut().asking.remove(self.key);
    }
}

impl Answers {
    pub fn tidy(&mut self) {
        self.kept.tidy();
    }

    fn forget(&mut self, is_over: impl Fn(i64) -> bool) {
        self.changes += 1;
        if !self.kept.is_empty() {
            self.kept.forget(|answer| is_over(answer.chat));
        }
    }
}

fn key_of(method: &str, params: &Params) -> String {
    let mut all: Vec<_> = params.all.iter().filter(|(_, value)| !value.is_null()).collect();
    all.sort_by_key(|(name, _)| *name);
    all.into_iter().fold(method.to_string(), |key, (name, value)| format!("{key}\n{name}={value}"))
}

fn chat_in(me: &Account, params: &Params, name: &str) -> Option<i64> {
    me.peers.borrow().id_of(params.get(name)?).ok()
}

fn is_lasting(method: &str, text: &str) -> bool {
    let is_gone = || serde_json::from_str::<Value>(text).is_ok_and(|about| NOT_KEPT_STATUS.iter().any(|status| about["status"] == *status));
    text.len() <= BIGGEST_KEPT_ANSWER && !(method == "getchatmember" && is_gone())
}

pub fn changed(me: &Account, method: &str) {
    if !ONLY_READS.iter().any(|start| method.rsplit('.').next().is_some_and(|name| name.to_ascii_lowercase().starts_with(start))) {
        me.answers.borrow_mut().forget(|_| true);
    }
}

pub fn told(me: &Account, update: &Value) {
    if me.answers.borrow().kept.is_empty() && me.answers.borrow().asking.is_empty() {
        return;
    }
    let about = [update, &update["participants"], &update["message"]].into_iter().find(|about| about["peer_id"].is_object() || place(about) != NO_CHAT).unwrap_or(update);
    if update["message"]["_"] != "messageService" && !update["_"].as_str().is_some_and(|name| TELL_OF_CHANGES.contains(&name)) {
        return;
    }
    let chat = chat_id_of(&about["peer_id"]).unwrap_or_else(|| place(about));
    me.answers.borrow_mut().forget(|other| other == chat);
}

pub async fn run(me: &Rc<Account>, method: &str, params: Params) -> Done {
    let name = method.to_ascii_lowercase();
    let is_kept = KEPT_ANSWERS.contains(&name.as_str());
    let seconds = me.meter.get(Limit::CacheSeconds) as f64;
    if seconds == 0.0 || !params.files.given.is_empty() || !is_kept && !SHARED_ANSWERS.contains(&name.as_str()) {
        return straight(me, &name, method, params).await;
    }
    let key = key_of(&name, &params);
    loop {
        let turn = {
            let mut answers = me.answers.borrow_mut();
            answers.kept.limit(me.meter.bytes(Limit::CacheMb) as usize, seconds);
            if let Some(answer) = answers.kept.get(&key).filter(|_| is_kept) {
                crate::debug!("[{}] The answer to {method} is still known.", me.id);
                return Ok(answer.text.to_string());
            }
            match answers.asking.get_mut(&key) {
                Some(line) => {
                    let (tell, turn) = oneshot::channel();
                    line.push(tell);
                    Some(turn)
                }
                None => {
                    answers.asking.insert(key.clone(), Vec::new());
                    None
                }
            }
        };
        match turn {
            Some(turn) => {
                if let Ok(done) = turn.await {
                    return done;
                }
            }
            None => return ask(me, &name, method, params, &key, is_kept).await,
        }
    }
}

async fn ask(me: &Rc<Account>, name: &str, method: &str, params: Params, key: &str, is_kept: bool) -> Done {
    let _asker = Asker { me, key };
    let place = Params { all: params.all.iter().filter(|(name, _)| *name == "chat_id").map(|(name, value)| (name.clone(), value.clone())).collect(), ..Params::default() };
    let before = me.answers.borrow().changes;
    let done = carry_out(me, method, params).await;
    let chat = chat_in(me, &place, "chat_id").unwrap_or(NO_CHAT);
    let mut answers = me.answers.borrow_mut();
    if let Some(text) = done.as_ref().ok().filter(|text| is_kept && answers.changes == before && is_lasting(name, text)) {
        answers.kept.put_heavy(key.to_string(), Answer { chat, text: text.as_str().into() }, text.len() + 2 * key.len());
    }
    let line = answers.asking.get_mut(key).map(std::mem::take).unwrap_or_default();
    line.into_iter().for_each(|tell| drop(tell.send(done.clone())));
    done
}

async fn straight(me: &Rc<Account>, name: &str, method: &str, params: Params) -> Done {
    if ONLY_READS.iter().any(|start| name.starts_with(start)) {
        return carry_out(me, method, params).await;
    }
    let given: Vec<Value> = PLACES_CHANGED.iter().filter_map(|name| params.get(name).cloned()).collect();
    let done = carry_out(me, method, params).await;
    let mut places: Vec<i64> = given.iter().filter_map(|chat| me.peers.borrow().id_of(chat).ok()).collect();
    places.push(me.id);
    if name.contains("sticker") || name.contains("emoji") {
        places.push(NO_CHAT);
    }
    me.answers.borrow_mut().forget(|chat| places.contains(&chat));
    done
}
