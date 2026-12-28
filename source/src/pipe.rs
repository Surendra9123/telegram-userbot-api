// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{signin, Account, ApiError};
use crate::admin;
use crate::engine::pause;
use crate::files::download::{self, Found};
use crate::http::{alone, body_of, Server};
use crate::methods::{self, media, Files, Params};
use crate::schema::encode::number;
use crate::updates;
use bytes::Bytes;
use serde_json::{json, Map, Value};
use std::fs::File;
use std::io::{BufRead, BufWriter, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use tokio::sync::{mpsc, oneshot, Notify, Semaphore, SemaphorePermit};

const LINES_WAITING: usize = 100;
const AT_ONCE: u32 = 1000;
const WRITTEN_AT_ONCE: usize = 100;
const UPDATES_AT_ONCE: usize = 100;
const WAIT: f64 = 50.0;
const LOOK_EVERY: f64 = 0.1;

type Line = (String, oneshot::Sender<()>);

pub struct Pipe {
    server: Rc<Server>,
    home: PathBuf,
    out: Sender<Line>,
    broken: Notify,
    turns: Semaphore,
}

fn read(lines: mpsc::Sender<Vec<u8>>) {
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = Vec::new();
        match input.read_until(b'\n', &mut line) {
            Ok(size) if size > 0 && lines.blocking_send(line).is_ok() => {}
            _ => return,
        }
    }
}

fn write(lines: Receiver<Line>) {
    let mut out = BufWriter::new(std::io::stdout().lock());
    while let Ok(first) = lines.recv() {
        let mut written = Vec::new();
        let mut next = Some(first);
        while let Some((line, done)) = next {
            if out.write_all(line.as_bytes()).is_err() {
                return;
            }
            written.push(done);
            next = if written.len() < WRITTEN_AT_ONCE { lines.try_recv().ok() } else { None };
        }
        if out.flush().is_err() {
            return;
        }
        for done in written {
            let _ = done.send(());
        }
    }
}

fn nobody_reads() -> bool {
    let mut out = libc::pollfd { fd: libc::STDOUT_FILENO, events: 0, revents: 0 };
    unsafe { libc::poll(&mut out, 1, 0) > 0 && out.revents & libc::POLLERR != 0 }
}

impl Pipe {
    pub fn new(server: Rc<Server>, home: PathBuf) -> Rc<Self> {
        let (out, lines) = channel();
        std::thread::spawn(move || write(lines));
        Rc::new(Pipe { server, home, out, broken: Notify::new(), turns: Semaphore::new(AT_ONCE as usize) })
    }

    pub async fn serve(self: &Rc<Self>) {
        let (tx, mut lines) = mpsc::channel(LINES_WAITING);
        std::thread::spawn(move || read(tx));
        loop {
            let line = tokio::select! {
                line = lines.recv() => line,
                _ = self.broken.notified() => return,
            };
            let Some(line) = line else { break };
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            tokio::select! {
                turn = self.turns.acquire() => turn.map(SemaphorePermit::forget).unwrap_or_default(),
                _ = self.broken.notified() => return,
            }
            let me = self.clone();
            tokio::task::spawn_local(async move {
                me.request(&line).await;
                me.turns.add_permits(1);
            });
        }
        self.idle().await;
    }

    pub async fn idle(&self) {
        while self.turns.available_permits() < AT_ONCE as usize && !nobody_reads() {
            self.server.app.accounts.borrow().values().for_each(|a| updates::end_reading(a));
            tokio::select! {
                _ = self.turns.acquire_many(AT_ONCE) => return,
                _ = pause(LOOK_EVERY) => {}
            }
        }
    }

    async fn say(&self, line: String) -> bool {
        let (done, written) = oneshot::channel();
        let good = self.out.send((line, done)).is_ok() && written.await.is_ok();
        if !good {
            self.broken.notify_one();
        }
        good
    }

    async fn request(self: &Rc<Self>, line: &[u8]) {
        let (id, result) = match serde_json::from_slice(line) {
            Ok(Value::Object(mut given)) => (given.remove("id").unwrap_or_default(), alone(self.server.clone(), self.clone().answer(given)).await),
            Ok(_) => (Value::Null, Err(ApiError::bad("a request must be a JSON object"))),
            Err(e) => (Value::Null, Err(ApiError::bad(format!("can't parse the JSON of the request: {e}")))),
        };
        self.say(format!("{{\"id\":{id},{}\n", &body_of(&result)[1..])).await;
    }

    async fn answer(self: Rc<Self>, mut given: Map<String, Value>) -> Result<String, ApiError> {
        let method = given.remove("method").and_then(|m| m.as_str().map(str::to_string)).ok_or_else(|| ApiError::bad("method not specified"))?;
        let account = given.remove("account").filter(|a| !a.is_null());
        let all = match given.remove("params") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(all)) => all,
            Some(_) => return Err(ApiError::bad("params must be a JSON object")),
        };
        if let Some(odd) = given.keys().next() {
            return Err(ApiError::bad(format!("a request has no field {odd}, parameters of the method belong into params")));
        }
        let (app, params) = (&self.server.app, Params { all, files: Files::default() });
        if method.eq_ignore_ascii_case("login") {
            return signin::handle(app, &params).await.map(|v| v.to_string());
        }
        if let Some(method) = method.strip_prefix("admin/") {
            return admin::run(app, method, params, 0).await;
        }
        let me = self.account(account.as_ref())?;
        let _pass = me.enter()?;
        if let Some(method) = method.strip_prefix("raw/") {
            return methods::raw(&me, method, params).await;
        }
        match method.to_ascii_lowercase().as_str() {
            "receiveupdates" => self.receive(me.clone(), &params),
            "downloadfile" => self.download(&me, &params).await,
            _ => methods::run(&me, &method, params).await,
        }
    }

    fn account(&self, wanted: Option<&Value>) -> Result<Rc<Account>, ApiError> {
        let all = self.server.app.accounts.borrow();
        let found = match wanted {
            Some(id) => all.values().find(|a| Some(a.id) == number(id)),
            None if all.len() > 1 => return Err(ApiError::bad("account not specified, several are logged in")),
            None => all.values().next(),
        };
        found.cloned().ok_or_else(|| ApiError::new(401, "Unauthorized: the account is not logged in, use the method login"))
    }

    fn receive(self: Rc<Self>, me: Rc<Account>, params: &Params) -> Result<String, ApiError> {
        if me.inbox.borrow().hook.is_some() {
            return Err(updates::hook_is_set());
        }
        tokio::task::spawn_local(self.hand_over(me, methods::allowed(params)?));
        Ok("true".into())
    }

    async fn hand_over(self: Rc<Self>, mut me: Rc<Account>, mut allowed: Option<Vec<String>>) {
        let mut offset = 0;
        loop {
            match updates::next(&me, offset, UPDATES_AT_ONCE, WAIT, allowed.take()).await {
                Ok((last, found)) => {
                    let lines: String = found.iter().map(|update| format!("{{\"account\":{},\"update\":{update}}}\n", me.id)).collect();
                    if !lines.is_empty() && !self.say(lines).await {
                        return;
                    }
                    offset = last + 1;
                }
                Err(e) if e.code == 409 => return,
                Err(e) if e.code == 401 => match self.account(Some(&me.id.into())) {
                    Ok(new) if !Rc::ptr_eq(&new, &me) => me = new,
                    _ => return,
                },
                Err(e) => {
                    let rest = if e.code == 503 { 0.0 } else { WAIT };
                    if !self.say(format!("{{\"account\":{},{}\n", me.id, &body_of(&Err(e))[1..])).await {
                        return;
                    }
                    pause(rest).await;
                }
            }
        }
    }

    async fn download(&self, me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
        let file = media::file_id(me, &params.text("file_id").ok_or_else(|| ApiError::bad("file_id not specified"))?)?;
        media::small_enough(me, &file)?;
        let path = self.home.join(params.text("path").ok_or_else(|| ApiError::bad("path not specified"))?);
        let size = file.size as u64;
        let found = if size == 0 { Found::Whole(download::small(me, file).await?) } else { download::read(me, file, 0..size).await? };
        let mut part = path.clone().into_os_string();
        part.push(".part");
        let size = save(&part, found).await.and_then(|size| std::fs::rename(&part, &path).map(|_| size)).map_err(|e| {
            let _ = std::fs::remove_file(&part);
            ApiError::bad(format!("{} cannot be written: {e}", path.display()))
        })?;
        Ok(json!({ "path": path.to_string_lossy(), "file_size": size }).to_string())
    }
}

async fn save(path: &std::ffi::OsStr, found: Found) -> std::io::Result<u64> {
    let mut file = File::create(path)?;
    let mut size = 0;
    let mut add = |data: Bytes| {
        size += data.len() as u64;
        file.write_all(&data)
    };
    match found {
        Found::Whole(data) => add(data)?,
        Found::Flow(mut flow) => {
            while let Some(data) = flow.recv().await {
                add(data?)?;
            }
        }
    }
    Ok(size)
}
