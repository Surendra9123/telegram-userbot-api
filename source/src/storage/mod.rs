// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod pack;
mod safe;

use crate::constants::storage::{CACHE_KB, CHANGES_AT_ONCE, FACT_ADDRESSES, FACT_CHANNEL, FACT_KEY, FACT_LIMITS, FACT_LOGIN, FACT_PEER, FACT_ROOM, FACT_STATE, GATHER, LOG_BYTES, LOG_PAGES, MORE_FILES, MOST_WAITING, READ_LIMIT, SHRINKS, SLOW_WRITE, STACK, TABLES, TIDY_AFTER, TIDY_EVERY, TRY_AGAIN};
use crate::schema::decode::base64_of;
use crate::schema::encode::from_base64;
use crate::storage::pack::{pack, unpack};
use crate::storage::safe::Safe;
use crate::utils::{self, system};
use rusqlite::{params, Connection, Transaction};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

pub struct Waiting {
    pub id: i64,
    pub chat: i64,
    pub date: i64,
    pub size: usize,
    text: Option<String>,
}

#[derive(Clone, Copy, Default)]
pub struct Position {
    pub pts: i32,
    pub newest: i32,
}

impl Position {
    fn read(data: &[u8]) -> Option<Self> {
        let number = |at: usize| data.get(at..at + 4)?.try_into().ok().map(i32::from_le_bytes);
        Some(Position { pts: number(0)?, newest: number(4).unwrap_or(0) })
    }

    fn written(self) -> [u8; 8] {
        ((self.newest as u32 as u64) << 32 | self.pts as u32 as u64).to_le_bytes()
    }
}

#[derive(Default)]
pub struct Saved {
    pub id: i64,
    pub token: String,
    pub dc: i32,
    pub api_id: i32,
    pub key: Vec<u8>,
    pub me: Value,
    pub state: Value,
    pub peers: Vec<(i64, String)>,
    pub channels: HashMap<i64, Position>,
    pub updates: Vec<Waiting>,
    pub keys: Vec<(i32, Vec<u8>)>,
    pub limits: Value,
    pub addresses: Value,
    pub rooms: Vec<(i64, String)>,
}

pub enum Change {
    Login { token: String, dc: i32, api_id: i32, key: Vec<u8>, me: Value },
    State(String),
    Peer(i64, String),
    Forget(i64),
    Room(i64, Option<String>),
    Channel(i64, Position),
    Limits(String),
    Addresses(String),
    Key(i32, Vec<u8>),
    Update(i64, i64, String),
    Confirmed(i64),
    Delivered(i64),
    Together(Vec<Change>),
    Read { from: i64, to: i64, done: tokio::sync::oneshot::Sender<Vec<(i64, String)>> },
    Remove,
    Close,
    Flush(tokio::sync::oneshot::Sender<()>),
}

pub type Stored = tokio::sync::mpsc::UnboundedSender<(i64, i64, bool)>;

pub struct Vault {
    folder: PathBuf,
    master: [u8; 32],
    stored: Stored,
}

pub struct Store {
    tx: Sender<Change>,
}

struct Book {
    db: Connection,
    safe: Safe,
    path: PathBuf,
    account: i64,
    stored: Stored,
}

#[derive(Default)]
struct Newest<'a> {
    state: Option<&'a String>,
    channels: HashMap<i64, Position>,
    confirmed: i64,
}

impl Change {
    fn confirmed(&self) -> i64 {
        match self {
            Change::Together(all) => all.iter().map(Change::confirmed).max().unwrap_or(0),
            Change::Confirmed(before) => *before,
            _ => 0,
        }
    }
}

fn json(text: &[u8]) -> Value {
    serde_json::from_slice(text).unwrap_or(Value::Null)
}

fn chat_in(text: &str) -> i64 {
    let whole: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    whole.as_object().and_then(|all| all.values().find_map(|v| v["chat"]["id"].as_i64())).unwrap_or(0)
}

pub fn small_databases() {
    let (size, count): (i32, i32) = (128, 48);
    unsafe { rusqlite::ffi::sqlite3_config(rusqlite::ffi::SQLITE_CONFIG_LOOKASIDE, size, count) };
}

fn prepare(db: &Connection) -> rusqlite::Result<()> {
    let now: i64 = db.query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
    if now != SHRINKS {
        db.pragma_update(None, "auto_vacuum", SHRINKS)?;
        db.execute_batch("VACUUM")?;
    }
    Ok(())
}

fn more(path: &Path, what: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(what);
    name.into()
}

fn master_key(path: &Path, needed: bool) -> Result<[u8; 32], String> {
    let name = path.display();
    match fs::read_to_string(path) {
        Ok(text) => from_base64(&text).and_then(|k| k.try_into().ok()).ok_or_else(|| format!("{name} is damaged. The accounts cannot be read without it.")),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{name} cannot be read: {e}.")),
        Err(_) if needed => Err(format!("{name} is missing. The accounts cannot be read without it. Put it back, or remove the accounts folder and log in again.")),
        Err(_) => {
            let key: [u8; 32] = utils::random();
            let write = || {
                let mut file = system::new_private_file(path)?;
                file.write_all(format!("{}\n", base64_of(&key)).as_bytes())?;
                file.sync_all()
            };
            write().map(|_| key).map_err(|e| format!("{name} cannot be written: {e}."))
        }
    }
}

fn set_aside(path: &Path) -> std::io::Result<()> {
    let aside = more(path, ".damaged");
    for end in MORE_FILES {
        match fs::rename(more(path, end), more(&aside, end)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

impl Vault {
    pub fn open(folder: &str, key: &str, stored: Stored) -> Result<(Self, Vec<(Store, Saved)>), String> {
        let bad = |e: std::io::Error| format!("{folder} cannot be used: {e}.");
        let folder_path = PathBuf::from(folder);
        system::private_folder(&folder_path).map_err(bad)?;
        let mut ids = Vec::new();
        for entry in fs::read_dir(&folder_path).map_err(bad)? {
            let name = entry.map_err(bad)?.file_name();
            ids.extend(name.to_str().and_then(|n| n.strip_suffix(".db")?.parse::<i64>().ok()));
        }
        ids.sort();
        let vault = Vault { folder: folder_path, master: master_key(Path::new(key), !ids.is_empty())?, stored };
        let mut all = Vec::new();
        for id in ids {
            match vault.load(id) {
                Ok(found) => all.push(found),
                Err(e) => crate::error!("[{id}] {} cannot be read ({e}). Log in again with this account.", vault.path(id).display()),
            }
        }
        Ok((vault, all))
    }

    fn path(&self, id: i64) -> PathBuf {
        self.folder.join(format!("{id}.db"))
    }

    fn book(&self, id: i64) -> rusqlite::Result<Book> {
        let path = self.path(id);
        let db = Connection::open(&path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "cache_size", -CACHE_KB)?;
        if let Err(e) = prepare(&db) {
            crate::warning!("[{id}] The database cannot be made to shrink ({e}).");
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "wal_autocheckpoint", LOG_PAGES)?;
        db.pragma_update(None, "journal_size_limit", LOG_BYTES)?;
        db.execute_batch(TABLES)?;
        system::only_mine(&path);
        Ok(Book { db, safe: Safe::new(&self.master, id), path, account: id, stored: self.stored.clone() })
    }

    pub fn size(&self, id: i64) -> u64 {
        MORE_FILES.iter().filter_map(|end| fs::metadata(more(&self.path(id), end)).ok()).map(|m| m.len()).sum()
    }

    fn load(&self, id: i64) -> Result<(Store, Saved), String> {
        let mut book = self.book(id).map_err(|e| e.to_string())?;
        let mut saved = book.login()?;
        if let Err(e) = book.rest(&mut saved, false) {
            crate::error!("[{id}] The database is damaged ({e}). What can be read is moved to a new one.");
            saved = book.login()?;
            let _ = book.rest(&mut saved, true);
            drop(book);
            book = self.fresh(id)?;
            book.write(&[saved.all()]).map_err(|e| e.to_string())?;
            saved.updates.iter_mut().for_each(|u| u.text = None);
        }
        Ok((book.start()?, saved))
    }

    fn fresh(&self, id: i64) -> Result<Book, String> {
        set_aside(&self.path(id)).map_err(|e| e.to_string())?;
        self.book(id).map_err(|e| e.to_string())
    }

    pub fn create(&self, id: i64) -> Result<Store, String> {
        self.fresh(id)?.start()
    }
}

impl Saved {
    pub fn login(&self) -> Change {
        Change::Login { token: self.token.clone(), dc: self.dc, api_id: self.api_id, key: self.key.clone(), me: self.me.clone() }
    }

    fn all(&self) -> Change {
        let mut out = vec![self.login(), Change::State(self.state.to_string()), Change::Limits(self.limits.to_string()), Change::Addresses(self.addresses.to_string())];
        out.extend(self.peers.iter().map(|(id, data)| Change::Peer(*id, data.clone())));
        out.extend(self.channels.iter().map(|(id, position)| Change::Channel(*id, *position)));
        out.extend(self.rooms.iter().map(|(chat, call)| Change::Room(*chat, Some(call.clone()))));
        out.extend(self.keys.iter().map(|(dc, key)| Change::Key(*dc, key.clone())));
        out.extend(self.updates.iter().map(|u| Change::Update(u.id, u.date, u.text.clone().unwrap_or_default())));
        Change::Together(out)
    }
}

impl Book {
    fn login(&self) -> Result<Saved, String> {
        let place = self.safe.place(FACT_LOGIN, 0);
        let data = self.db.query_row("SELECT data FROM facts WHERE place = ?", [place], |r| r.get(0)).map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => "it does not fit the key".to_string(),
            other => other.to_string(),
        })?;
        let login = json(&self.safe.open(place, data).ok_or("the login in it is damaged")?[9..]);
        let text = |name: &str| login[name].as_str().unwrap_or("").to_string();
        let key = from_base64(&text("key")).filter(|k| k.len() == 256).ok_or("the login in it is damaged")?;
        let number = |name: &str| login[name].as_i64().unwrap_or(0) as i32;
        Ok(Saved { id: self.account, token: text("token"), dc: number("dc"), api_id: number("api_id"), key, me: login["me"].clone(), ..Saved::default() })
    }

    fn rest(&self, out: &mut Saved, with_texts: bool) -> Result<(), String> {
        let wrong = |e: rusqlite::Error| e.to_string();
        let mut damaged = 0;
        let mut facts = self.db.prepare("SELECT place, data FROM facts").map_err(wrong)?;
        for row in facts.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get(1)?))).map_err(wrong)? {
            let (place, data) = row.map_err(wrong)?;
            let Some(data) = self.safe.open(place, data).filter(|d| d.len() >= 9) else {
                damaged += 1;
                continue;
            };
            let (id, data) = (i64::from_le_bytes(data[1..9].try_into().unwrap_or_default()), (data[0], &data[9..]));
            match data {
                (FACT_STATE, data) => out.state = json(data),
                (FACT_LIMITS, data) => out.limits = json(data),
                (FACT_ADDRESSES, data) => out.addresses = json(data),
                (FACT_PEER, data) => out.peers.push((id, String::from_utf8_lossy(data).into_owned())),
                (FACT_ROOM, data) => out.rooms.push((id, String::from_utf8_lossy(data).into_owned())),
                (FACT_CHANNEL, data) => out.channels.extend(Position::read(data).map(|position| (id, position))),
                (FACT_KEY, data) => out.keys.push((id as i32, data.to_vec())),
                _ => {}
            }
        }
        let mut updates = self.db.prepare("SELECT id, date, data FROM updates ORDER BY id").map_err(wrong)?;
        for row in updates.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get(1)?, r.get(2)?))).map_err(wrong)? {
            let (id, date, data) = row.map_err(wrong)?;
            match self.safe.open(id, data).and_then(unpack) {
                Some(text) => out.updates.push(Waiting { id, chat: chat_in(&text), date, size: text.len(), text: Some(text).filter(|_| with_texts) }),
                None => damaged += 1,
            }
        }
        let sound: String = self.db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0)).map_err(wrong)?;
        crate::debug!("[{}] The database was read: {} people and chats, {} channels, {} waiting updates.", self.account, out.peers.len(), out.channels.len(), out.updates.len());
        match (damaged, sound.as_str()) {
            (0, "ok") => Ok(()),
            (0, _) => Err(sound),
            _ => Err(format!("{damaged} entries")),
        }
    }

    fn texts(&self, from: i64, to: i64) -> rusqlite::Result<Vec<(i64, String)>> {
        let mut ask = self.db.prepare_cached("SELECT id, data FROM updates WHERE id BETWEEN ? AND ? ORDER BY id")?;
        let rows = ask.query_map([from, to], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.map(|row| row.map(|(id, data)| Some((id, self.safe.open(id, data).and_then(unpack)?)))).filter_map(Result::transpose).collect()
    }

    fn tidy(&self) {
        for what in ["incremental_vacuum", "wal_checkpoint(TRUNCATE)", "shrink_memory"] {
            if let Ok(mut work) = self.db.prepare(&format!("PRAGMA {what}")) {
                if let Ok(mut rows) = work.query([]) {
                    while let Ok(Some(_)) = rows.next() {}
                }
            }
        }
    }

    fn receive(&self, change: Change, others: &mut Vec<Change>) {
        match change {
            Change::Read { from, to, done } => match self.texts(from, to) {
                Ok(found) => drop(done.send(found)),
                Err(e) => crate::error!("[Disk] The waiting updates of {} cannot be read: {e}", self.account),
            },
            other => others.push(other),
        }
    }

    fn fact(&self, tx: &Transaction, kind: u8, id: i64, data: &[u8]) -> rusqlite::Result<usize> {
        let mut whole = vec![kind];
        whole.extend_from_slice(&id.to_le_bytes());
        whole.extend_from_slice(data);
        let place = self.safe.place(kind, id);
        tx.prepare_cached("INSERT OR REPLACE INTO facts VALUES(?, ?)")?.execute(params![place, self.safe.close(place, &whole)])
    }

    fn no_fact(&self, tx: &Transaction, kind: u8, id: i64) -> rusqlite::Result<usize> {
        tx.prepare_cached("DELETE FROM facts WHERE place = ?")?.execute([self.safe.place(kind, id)])
    }

    fn write(&self, changes: &[Change]) -> rusqlite::Result<()> {
        let tx = self.db.unchecked_transaction()?;
        let mut newest = Newest::default();
        newest.confirmed = changes.iter().map(Change::confirmed).max().unwrap_or(0);
        changes.iter().try_for_each(|c| self.write_one(&tx, c, &mut newest))?;
        if let Some(state) = newest.state {
            self.fact(&tx, FACT_STATE, 0, state.as_bytes())?;
        }
        newest.channels.iter().try_for_each(|(id, position)| self.fact(&tx, FACT_CHANNEL, *id, &position.written()).map(|_| ()))?;
        tx.commit()
    }

    fn write_one<'a>(&self, tx: &Transaction, change: &'a Change, newest: &mut Newest<'a>) -> rusqlite::Result<()> {
        match change {
            Change::Together(all) => return all.iter().try_for_each(|c| self.write_one(tx, c, newest)),
            Change::State(state) => newest.state = Some(state),
            Change::Channel(id, position) => {
                newest.channels.insert(*id, *position);
            }
            Change::Update(id, ..) if *id < newest.confirmed => {}
            other => {
                self.write_other(tx, other)?;
            }
        }
        Ok(())
    }

    fn write_other(&self, tx: &Transaction, change: &Change) -> rusqlite::Result<usize> {
        Ok(match change {
            Change::Login { token, dc, api_id, key, me } => {
                let login = json!({ "token": token, "dc": dc, "api_id": api_id, "key": base64_of(key), "me": me });
                self.fact(tx, FACT_LOGIN, 0, login.to_string().as_bytes())?
            }
            Change::Limits(limits) => self.fact(tx, FACT_LIMITS, 0, limits.as_bytes())?,
            Change::Addresses(found) => self.fact(tx, FACT_ADDRESSES, 0, found.as_bytes())?,
            Change::Peer(id, data) => self.fact(tx, FACT_PEER, *id, data.as_bytes())?,
            Change::Room(chat, Some(call)) => self.fact(tx, FACT_ROOM, *chat, call.as_bytes())?,
            Change::Forget(id) => self.no_fact(tx, FACT_PEER, *id)?,
            Change::Room(chat, None) => self.no_fact(tx, FACT_ROOM, *chat)?,
            Change::Key(dc, key) => self.fact(tx, FACT_KEY, *dc as i64, key)?,
            Change::Update(id, date, text) => {
                tx.prepare_cached("INSERT OR REPLACE INTO updates VALUES(?, ?, ?)")?.execute(params![id, date, self.safe.close(*id, &pack(text))])?
            }
            Change::Confirmed(before) => tx.prepare_cached("DELETE FROM updates WHERE id < ?")?.execute([before])?,
            Change::Delivered(id) => tx.prepare_cached("DELETE FROM updates WHERE id = ?")?.execute([id])?,
            _ => 0,
        })
    }

    fn tell(&self, change: &Change, on_disk: bool) {
        match change {
            Change::Update(id, ..) => {
                let _ = self.stored.send((self.account, *id, on_disk));
            }
            Change::Together(all) => all.iter().for_each(|c| self.tell(c, on_disk)),
            _ => {}
        }
    }

    fn start(self) -> Result<Store, String> {
        let (tx, rx) = channel();
        std::thread::Builder::new().name("Store".into()).stack_size(STACK).spawn(move || self.work(rx)).map_err(|e| e.to_string())?;
        Ok(Store { tx })
    }

    fn work(self, rx: Receiver<Change>) {
        let (mut untidy, mut tidied, mut written) = (false, Instant::now(), None::<Instant>);
        loop {
            let first = match rx.recv_timeout(if untidy { TIDY_AFTER } else { Duration::MAX }) {
                Ok(first) => first,
                Err(RecvTimeoutError::Timeout) => {
                    self.tidy();
                    (untidy, tidied) = (false, Instant::now());
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if untidy && tidied.elapsed() > TIDY_EVERY {
                self.tidy();
                tidied = Instant::now();
            }
            untidy = true;
            let mut changes = Vec::new();
            self.receive(first, &mut changes);
            if let Some(rest) = written.and_then(|at| GATHER.checked_sub(at.elapsed())).filter(|_| !changes.is_empty()) {
                std::thread::sleep(rest);
            }
            while changes.len() < CHANGES_AT_ONCE {
                let Ok(next) = rx.try_recv() else { break };
                self.receive(next, &mut changes);
            }
            let removed = changes.iter().any(|c| matches!(c, Change::Remove));
            let closed = removed || changes.iter().any(|c| matches!(c, Change::Close));
            let (mut fails, began) = (0u32, Instant::now());
            while !removed && !changes.is_empty() {
                let Err(e) = self.write(&changes) else {
                    if fails > 0 {
                        crate::notice!("[Disk] The database of {} can be written again after {} tries.", self.account, fails + 1);
                    } else if began.elapsed() > SLOW_WRITE {
                        crate::warning!("[Disk] Writing {} changes of {} took {:.1} s. The disk is slow.", changes.len(), self.account, began.elapsed().as_secs_f64());
                    }
                    changes.iter().for_each(|c| self.tell(c, true));
                    break;
                };
                fails += 1;
                if fails.is_power_of_two() {
                    crate::error!("[Disk] The database of {} cannot be written ({e}). Trying again.", self.account);
                }
                if fails == 1 {
                    changes.iter().for_each(|c| self.tell(c, false));
                }
                if changes.iter().any(|c| matches!(c, Change::Flush(_))) {
                    break;
                }
                if changes.len() > MOST_WAITING {
                    crate::error!("[Disk] {} changes of {} could not be written and are given up.", changes.len(), self.account);
                    break;
                }
                std::thread::sleep(TRY_AGAIN);
                let known = changes.len();
                while let Ok(next) = rx.try_recv() {
                    self.receive(next, &mut changes);
                }
                changes[known..].iter().for_each(|c| self.tell(c, false));
            }
            written = Some(Instant::now());
            let answers: Vec<_> = changes.into_iter().filter_map(|c| if let Change::Flush(done) = c { Some(done) } else { None }).collect();
            if closed {
                drop(self.db);
                for end in MORE_FILES.iter().filter(|_| removed) {
                    let _ = fs::remove_file(more(&self.path, end));
                }
                return answers.into_iter().for_each(|a| a.send(()).unwrap_or_default());
            }
            answers.into_iter().for_each(|a| a.send(()).unwrap_or_default());
        }
    }
}

impl Store {
    pub fn save(&self, change: Change) {
        let _ = self.tx.send(change);
    }

    pub async fn read(&self, from: i64, to: i64) -> Option<Vec<(i64, String)>> {
        let (done, found) = tokio::sync::oneshot::channel();
        self.save(Change::Read { from, to, done });
        let found = tokio::time::timeout(READ_LIMIT, found).await;
        if found.is_err() {
            crate::warning!("[Disk] The waiting updates were not read within {} s.", READ_LIMIT.as_secs());
        }
        found.ok()?.ok()
    }

    pub async fn close(&self) {
        self.save(Change::Close);
        self.flush().await;
    }

    pub async fn flush(&self) {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.save(Change::Flush(tx));
        if tokio::time::timeout(Duration::from_secs(3), rx).await.is_err() {
            crate::warning!("[Disk] The changes were not written within 3 s. The program keeps trying.");
        }
    }
}
