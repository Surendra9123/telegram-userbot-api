// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::carry_out;
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::config::Limit;
use crate::constants::methods::{BIGGEST_KEPT_ANSWER, IN_PASSING, KEPT_ANSWERS, NOT_KEPT_STATUS, ONLY_READS, PLACES_CHANGED, SHARED_ANSWERS, TOLD_ANSWER_LASTS, TOLD_KEPT, UNSETTLED_KEPT};
use crate::constants::updates::TELL_OF_CHANGES;
use crate::methods::params::Params;
use crate::updates::kinds::place;
use crate::utils::kept::Kept;
use crate::utils::now;
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::oneshot;

const NO_CHAT: i64 = 0;
const EVERYWHERE: i64 = i64::MIN;

type Done = Result<String, ApiError>;

struct Answer {
    chat: i64,
    text: Rc<str>,
    until: f64,
}

type Question = (u64, String);

pub struct Answers {
    kept: Kept<String, Answer>,
    asking: HashMap<Question, Vec<oneshot::Sender<Done>>>,
    changes: u64,
    unsettled: Kept<i64, ()>,
    told: Kept<i64, ()>,
}

struct Asker<'a> {
    me: &'a Account,
    key: &'a Question,
}

impl Default for Answers {
    fn default() -> Self {
        let (unsettled, told) = (Kept::new(UNSETTLED_KEPT.0, UNSETTLED_KEPT.1), Kept::new(TOLD_KEPT.0, TOLD_KEPT.1));
        Answers { kept: Kept::default(), asking: HashMap::new(), changes: 0, unsettled, told }
    }
}

impl Drop for Asker<'_> {
    fn drop(&mut self) {
        self.me.answers.borrow_mut().asking.remove(self.key);
    }
}

impl Answers {
    pub fn count(&self) -> usize {
        self.kept.len()
    }

    pub fn tidy(&mut self) {
        self.kept.tidy();
        self.unsettled.tidy();
        self.told.tidy();
    }

    fn forget(&mut self, is_over: impl Fn(i64) -> bool) {
        self.changes += 1;
        if !self.kept.is_empty() {
            self.kept.forget(|answer| is_over(answer.chat));
        }
    }

    fn change(&mut self, name: &str, places: &[i64]) {
        self.forget(|chat| places.contains(&chat) || places.contains(&EVERYWHERE));
        if !starts_with_one_of(name, &IN_PASSING) {
            for place in places {
                self.unsettled.put(*place, ());
            }
        }
    }

    fn lasts(&self, chat: i64) -> f64 {
        match () {
            _ if [chat, EVERYWHERE].iter().any(|place| self.unsettled.get(place).is_some()) => 0.0,
            _ if self.told.get(&chat).is_some() => TOLD_ANSWER_LASTS,
            _ => f64::INFINITY,
        }
    }
}

fn starts_with_one_of(name: &str, starts: &[&str]) -> bool {
    starts.iter().any(|start| name.starts_with(start))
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
    let name = method.rsplit('.').next().unwrap_or(method).to_ascii_lowercase();
    if !starts_with_one_of(&name, &ONLY_READS) {
        me.answers.borrow_mut().change(&name, &[EVERYWHERE]);
    }
}

pub fn told(me: &Account, update: &Value) {
    if update["message"]["_"] != "messageService" && !update["_"].as_str().is_some_and(|name| TELL_OF_CHANGES.contains(&name)) || me.meter.get(Limit::CacheSeconds) == 0 {
        return;
    }
    let about = [update, &update["participants"], &update["message"]].into_iter().find(|about| about["peer_id"].is_object() || place(about) != NO_CHAT).unwrap_or(update);
    let chat = chat_id_of(&about["peer_id"]).unwrap_or_else(|| place(about));
    let mut answers = me.answers.borrow_mut();
    answers.forget(|other| other == chat);
    answers.told.put(chat, ());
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
        let question = (me.answers.borrow().changes, key.clone());
        let turn = {
            let mut answers = me.answers.borrow_mut();
            answers.kept.limit(me.meter.bytes(Limit::CacheMb) as usize, seconds);
            if let Some(answer) = answers.kept.get(&key).filter(|answer| is_kept && now() < answer.until) {
                crate::debug!("[{}] The answer to {method} is still known.", me.id);
                return Ok(answer.text.to_string());
            }
            match answers.asking.get_mut(&question) {
                Some(line) => {
                    let (tell, turn) = oneshot::channel();
                    line.push(tell);
                    Some(turn)
                }
                None => {
                    answers.asking.insert(question.clone(), Vec::new());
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
            None => return ask(me, &name, method, params, &question, is_kept).await,
        }
    }
}

async fn ask(me: &Rc<Account>, name: &str, method: &str, params: Params, key: &Question, is_kept: bool) -> Done {
    let _asker = Asker { me, key };
    let place = Params { all: params.all.iter().filter(|(name, _)| *name == "chat_id").map(|(name, value)| (name.clone(), value.clone())).collect(), ..Params::default() };
    let done = carry_out(me, method, params).await;
    let chat = chat_in(me, &place, "chat_id").unwrap_or(NO_CHAT);
    let mut answers = me.answers.borrow_mut();
    let lasts = answers.lasts(chat);
    if let Some(text) = done.as_ref().ok().filter(|text| is_kept && answers.changes == key.0 && lasts > 0.0 && is_lasting(name, text)) {
        answers.kept.put_heavy(key.1.clone(), Answer { chat, text: text.as_str().into(), until: now() + lasts }, text.len() + 2 * key.1.len());
    }
    let line = answers.asking.get_mut(key).map(std::mem::take).unwrap_or_default();
    line.into_iter().for_each(|tell| drop(tell.send(done.clone())));
    done
}

async fn straight(me: &Rc<Account>, name: &str, method: &str, params: Params) -> Done {
    if starts_with_one_of(name, &ONLY_READS) {
        return carry_out(me, method, params).await;
    }
    let given: Vec<Value> = PLACES_CHANGED.iter().filter_map(|name| params.get(name).cloned()).collect();
    let done = carry_out(me, method, params).await;
    let mut places: Vec<i64> = given.iter().filter_map(|chat| me.peers.borrow().id_of(chat).ok()).collect();
    places.push(me.id);
    if name.contains("sticker") || name.contains("emoji") {
        places.push(NO_CHAT);
    }
    me.answers.borrow_mut().change(name, &places);
    done
}
