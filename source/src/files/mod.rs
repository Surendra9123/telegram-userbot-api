// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod download;
pub mod id;
pub mod source;
pub mod upload;

use crate::accounts::{Account, ApiError};
use crate::engine::crypto::Key;
use crate::engine::keys::new_key;
use crate::engine::pool::{Plan, Pool};
use crate::engine::{beside, pause, Failure, TEST};
use crate::schema::encode::from_base64;
use crate::storage::Change;
use crate::utils;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::{mpsc, Mutex, Semaphore};

const WITHOUT_UPDATES: u32 = 0xbf9459b7;
const LINKS: usize = 4;
const AT_ONCE: usize = 16;
const IDLE: f64 = if cfg!(feature = "fake") { 6.0 } else { 600.0 };
const LOOK_EVERY: f64 = 2.0;
const ONE_TRY: f64 = 60.0;
const GIVE_UP_AFTER: f64 = 180.0;
const LONGEST_REST: u32 = 60;
const PAUSE: f64 = 0.5;
const PAUSE_MAX: f64 = 5.0;

struct Door {
    dc: i32,
    key: [u8; 8],
    pool: Pool,
    places: Semaphore,
    used: Cell<f64>,
    entered: Mutex<u64>,
}

pub struct Files {
    doors: RefCell<HashMap<i32, Rc<Door>>>,
    keys: RefCell<HashMap<i32, Vec<u8>>>,
    turns: RefCell<HashMap<i32, Rc<Mutex<()>>>>,
}

impl Files {
    pub fn new(keys: Vec<(i32, Vec<u8>)>) -> Self {
        Files { doors: RefCell::default(), keys: RefCell::new(keys.into_iter().collect()), turns: RefCell::default() }
    }

    pub fn close(&self) {
        self.doors.borrow_mut().drain().for_each(|(_, door)| door.pool.close());
    }

    fn shut(&self, door: &Rc<Door>) {
        let mut doors = self.doors.borrow_mut();
        if doors.get(&door.dc).is_some_and(|d| Rc::ptr_eq(d, door)) {
            doors.remove(&door.dc);
        }
        door.pool.close();
    }
}

fn whole_key(bytes: &[u8]) -> Option<Rc<Key>> {
    bytes.try_into().ok().map(|b| Rc::new(Key::new(b)))
}

async fn door(me: &Rc<Account>, dc: i32) -> Result<Rc<Door>, Failure> {
    let known = || {
        let door = me.files.doors.borrow().get(&dc).cloned()?;
        let fits = dc != me.home() || door.key == me.key().id;
        if !fits {
            me.files.shut(&door);
        }
        fits.then_some(door)
    };
    if let Some(door) = known() {
        return Ok(door);
    }
    let turn = me.files.turns.borrow_mut().entry(dc).or_default().clone();
    let _turn = turn.lock().await;
    if let Some(door) = known() {
        return Ok(door);
    }
    let home = dc == me.home();
    let saved = me.files.keys.borrow().get(&dc).and_then(|k| whole_key(k));
    let (key, salt, entered) = match (home, saved) {
        (true, _) => (me.key(), 0, 1),
        (false, Some(key)) => (key, 0, 1),
        (false, None) => {
            let made = new_key(&me.id.to_string(), &me.net(), dc).await?;
            (Rc::new(Key::new(made.key)), made.salt, 0)
        }
    };
    let schema = &me.app.schema;
    let greeting = schema.method("help.getNearestDc").map_or(Vec::new(), |d| quiet(&d.id.to_le_bytes()));
    let plan = Plan { who: me.id.to_string().into(), key: key.clone(), net: me.net(), dc, salt, hello: me.hello(), greeting, links: LINKS, bulk: true, careful: false };
    let (events, _) = mpsc::unbounded_channel();
    let door = Rc::new(Door { dc, key: key.id, pool: Pool::start(plan, events), places: Semaphore::new(AT_ONCE), used: Cell::new(utils::now()), entered: Mutex::new(entered) });
    if entered == 0 {
        if let Err(e) = enter(me, &door, 0).await {
            door.pool.close();
            return Err(e);
        }
        me.files.keys.borrow_mut().insert(dc, key.bytes().to_vec());
        me.store.save(Change::Key(dc, key.bytes().to_vec()));
    }
    if me.closed.get() {
        door.pool.close();
        return Err(Failure::down("the account was closed"));
    }
    crate::debug!("[{}] {LINKS} file connections to data center {dc} are open", me.id);
    me.files.doors.borrow_mut().insert(dc, door.clone());
    tokio::task::spawn_local(close_when_idle(me.clone(), door.clone()));
    Ok(door)
}

async fn close_when_idle(me: Rc<Account>, door: Rc<Door>) {
    while utils::now() - door.used.get() < IDLE || door.places.available_permits() < AT_ONCE {
        pause(LOOK_EVERY).await;
        if !me.files.doors.borrow().get(&door.dc).is_some_and(|d| Rc::ptr_eq(d, &door)) {
            return;
        }
    }
    me.files.shut(&door);
}

async fn enter(me: &Rc<Account>, door: &Door, seen: u64) -> Result<(), Failure> {
    let mut entered = door.entered.lock().await;
    if *entered > seen {
        return Ok(());
    }
    let unclear = |e: ApiError| Failure::down(format!("no access to data center {}: {}", door.dc, e.text));
    let ticket = me.call("auth.exportAuthorization", &json!({ "dc_id": door.dc % TEST })).await.map_err(unclear)?;
    let ask = json!({ "id": ticket["id"], "bytes": ticket["bytes"] });
    let (_, body) = me.app.schema.write_method("auth.importAuthorization", &ask, &*me.peers.borrow()).map_err(|e| Failure::down(format!("{e:?}")))?;
    door.pool.carry(Rc::new(quiet(&body)), ONE_TRY).await?;
    crate::info!("[{}] has access to the files in data center {}", me.id, door.dc);
    *entered += 1;
    Ok(())
}

fn quiet(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 4);
    out.extend_from_slice(&WITHOUT_UPDATES.to_le_bytes());
    out.extend_from_slice(body);
    out
}

fn begin(me: &Account, method: &str) -> Vec<u8> {
    quiet(&me.app.schema.method(method).map_or([0; 4], |d| d.id.to_le_bytes()))
}

async fn ask(me: &Rc<Account>, dc: i32, body: Rc<Vec<u8>>) -> Result<Vec<u8>, Failure> {
    let dc = beside(me.home(), dc);
    let (mut end, mut fails) = (utils::now() + GIVE_UP_AFTER, 0);
    loop {
        if let Some(trouble) = me.trouble() {
            return Err(trouble);
        }
        let (e, entered) = match door(me, dc).await {
            Err(e) => (e, None),
            Ok(door) => {
                let place = door.places.acquire().await;
                door.used.set(utils::now());
                let seen = *door.entered.lock().await;
                let answer = door.pool.carry(body.clone(), ONE_TRY).await;
                door.used.set(utils::now());
                drop(place);
                match answer {
                    Ok(data) => return Ok(data),
                    Err(e) => (e, Some((door, seen))),
                }
            }
        };
        if me.closed.get() || utils::now() > end {
            return Err(e);
        }
        let wait = e.wait();
        match (&e, entered) {
            _ if wait > LONGEST_REST => return Err(e),
            _ if wait > 0 => {
                crate::info!("[{}] Telegram wants a pause of {wait} s for files in data center {dc}", me.id);
                end += wait as f64;
                pause(wait as f64).await;
                continue;
            }
            (Failure::KeyLost(_), Some((door, _))) => {
                me.files.shut(&door);
                if door.key == me.key().id {
                    return Err(if me.net().is_direct() { e } else { Failure::down(e.to_string()) });
                }
                me.files.keys.borrow_mut().remove(&dc);
            }
            (Failure::Refused(401, _), Some((door, seen))) if door.key != me.key().id => {
                if fails > 2 {
                    return Err(e);
                }
                if let Err(e) = enter(me, &door, seen).await {
                    crate::info!("[{}] no access to the files in data center {dc}: {e}", me.id);
                }
            }
            (Failure::Refused(code, _), _) if *code < 500 => return Err(e),
            _ => {}
        }
        fails += 1;
        crate::info!("[{}] a part of a file did not get through in data center {dc}, try {fails}: {e}", me.id);
        pause((PAUSE * 2f64.powi(fails.min(6) - 1)).min(PAUSE_MAX)).await;
    }
}

pub async fn elsewhere(me: &Rc<Account>, dc: i32, method: &str, params: &Value) -> Result<Value, ApiError> {
    let dc = beside(me.home(), dc);
    if dc == me.home() {
        return me.call(method, params).await;
    }
    let (def, body) = me.app.schema.write_method(method, params, &*me.peers.borrow()).map_err(|e| ApiError::bad(format!("{e:?}")))?;
    let data = through(me, dc, Rc::new(quiet(&body))).await?;
    me.app.schema.read(&def.gives, &data).map_err(|e| ApiError::new(500, format!("Internal Server Error: {e}")))
}

pub async fn through(me: &Rc<Account>, dc: i32, body: Rc<Vec<u8>>) -> Result<Vec<u8>, ApiError> {
    let dc = beside(me.home(), dc);
    let mut again = true;
    loop {
        let door = door(me, dc).await?;
        door.used.set(utils::now());
        let seen = *door.entered.lock().await;
        match door.pool.carry(body.clone(), ONE_TRY).await {
            Ok(data) => return Ok(data),
            Err(Failure::Refused(401, _)) if again => enter(me, &door, seen).await?,
            Err(Failure::KeyLost(_)) if again => {
                me.files.shut(&door);
                me.files.keys.borrow_mut().remove(&dc);
            }
            Err(e) => return Err(e.into()),
        }
        again = false;
    }
}

fn find<'a>(value: &'a Value, id: i64) -> Option<&'a str> {
    match value {
        Value::Object(all) => {
            if ["document", "photo"].iter().any(|n| value["_"] == *n) && value["id"] == id {
                return value["file_reference"].as_str();
            }
            all.values().find_map(|v| find(v, id))
        }
        Value::Array(all) => all.iter().find_map(|v| find(v, id)),
        _ => None,
    }
}

pub fn is_old(text: &str) -> bool {
    text.contains("FILE_REFERENCE_")
}

pub fn reference(me: &Account, file: &id::FileId) -> Vec<u8> {
    me.inbox.borrow().recent.reference(file.id).unwrap_or_else(|| file.reference.clone())
}

pub async fn renew(me: &Rc<Account>, file: &id::FileId) -> Result<Vec<u8>, ApiError> {
    let gone = || ApiError::bad("wrong file_id or the file is temporarily unavailable");
    let place = file.place;
    if place.account != me.id || file.of_a_chat() || place.from == id::FROM_MESSAGE && place.message == 0 {
        return Err(gone());
    }
    let ids = json!([{ "_": "inputMessageID", "id": place.message }]);
    let answer = match (place.from, crate::accounts::peers::channel_id(place.chat)) {
        (id::FROM_PROFILE, _) => me.call("photos.getUserPhotos", &json!({ "user_id": place.chat, "offset": -1, "max_id": file.id, "limit": 1 })).await,
        (id::FROM_SET, _) => me.call("messages.getStickerSet", &json!({ "stickerset": { "_": "inputStickerSetID", "id": place.chat, "access_hash": place.message } })).await,
        (id::FROM_EMOJI, _) => me.call("messages.getCustomEmojiDocuments", &json!({ "document_id": [file.id] })).await,
        (id::FROM_STORY, _) => me.call("stories.getStoriesByID", &json!({ "peer": place.chat, "id": [place.message] })).await,
        (_, Some(_)) => me.call("channels.getMessages", &json!({ "channel": place.chat, "id": ids })).await,
        _ => me.call("messages.getMessages", &json!({ "id": ids })).await,
    };
    let answer = match answer {
        Err(e) if e.code == 400 || e.code == 403 => {
            crate::info!("[{}] the file reference of file {} cannot be renewed: {}", me.id, file.id, e.text);
            return Err(gone());
        }
        other => other?,
    };
    let fresh = find(&answer, file.id).and_then(from_base64).ok_or_else(gone)?;
    crate::debug!("[{}] the file reference of file {} was renewed", me.id, file.id);
    me.inbox.borrow_mut().recent.learn(file.id, fresh.clone());
    Ok(fresh)
}
