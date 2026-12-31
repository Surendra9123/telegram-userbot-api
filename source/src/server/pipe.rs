// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::admin;
use super::http::{alone, body_of, Server};
use crate::accounts::{signin, Account, ApiError};
use crate::constants::files::DOWNLOAD_PART;
use crate::constants::server::{ALONE_FOR, ANSWERS_AT_ONCE, FREE_TURNS, LAST_ANSWERS, LINES_WAITING, PIPE_LOOK_EVERY, PIPE_REQUESTS_AT_ONCE, PIPE_WAIT, TURNS_A_SECOND, UPDATES_AT_ONCE};
#[cfg(unix)]
use crate::constants::server::{SHARED_STAY, SOCKET};
use crate::constants::telegram::TEST_SERVERS;
use crate::engine::network::book;
use crate::engine::{beside, pause, HEARD_AT};
use crate::files::download::{self, Found};
use crate::files::source::Source;
use crate::files::upload::{self, upload, Piece};
use crate::files::watch::Watch;
use crate::methods::messages::media;
use crate::methods::params::{Attached, Files, Params};
use crate::schema::decode::base64_of;
use crate::schema::encode::{from_base64, number, truth};
use crate::updates::rules::Handlers;
use crate::utils::{self, log, system};
use crate::{methods, updates};
use bytes::Bytes;
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
#[cfg(unix)]
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc::{self, unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::{oneshot, Notify, Semaphore, SemaphorePermit};

pub type Line = (String, oneshot::Sender<()>);

#[derive(Clone, Default)]
struct Wanted {
    kinds: Option<Vec<String>>,
    handlers: Option<Value>,
    patience: f64,
}

pub struct Pipe {
    server: Rc<Server>,
    home: PathBuf,
    out: UnboundedSender<Line>,
    is_shared: bool,
    is_broken: Cell<bool>,
    is_ending: Cell<bool>,
    cut_at: Cell<Option<f64>>,
    broken: Notify,
    turns: Semaphore,
    reading: RefCell<HashMap<i64, Wanted>>,
    loading: RefCell<HashMap<String, Files>>,
}

struct Loading<'a> {
    pipe: &'a Pipe,
    id: String,
    files: Files,
}

impl<'a> Loading<'a> {
    fn begin(pipe: &'a Pipe, id: String, files: Files) -> Self {
        pipe.loading.borrow_mut().insert(id.clone(), files.clone());
        Loading { pipe, id, files }
    }
}

impl Drop for Loading<'_> {
    fn drop(&mut self) {
        let mut all = self.pipe.loading.borrow_mut();
        if all.get(&self.id).is_some_and(|files| Rc::ptr_eq(files, &self.files)) {
            all.remove(&self.id);
        }
        self.files.watch.end();
    }
}

thread_local! {
    static PARTS: RefCell<HashSet<PathBuf>> = RefCell::default();
}

struct Part(PathBuf);

impl Part {
    fn of(path: &Path) -> Self {
        PARTS.with_borrow_mut(|open| {
            let named = |number: u32| {
                let mut name = path.as_os_str().to_owned();
                name.push(if number > 1 { format!(".{number}.part") } else { ".part".into() });
                PathBuf::from(name)
            };
            let part = (1..).map(named).find(|part| !open.contains(part)).unwrap_or_default();
            open.insert(part.clone());
            Part(part)
        })
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        PARTS.with_borrow_mut(|open| open.remove(&self.0));
    }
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

fn write(mut lines: UnboundedReceiver<Line>) {
    let mut out = BufWriter::new(std::io::stdout().lock());
    while let Some(first) = lines.blocking_recv() {
        let mut written = Vec::new();
        let mut next = Some(first);
        while let Some((line, done)) = next {
            if out.write_all(line.as_bytes()).is_err() {
                return;
            }
            written.push(done);
            next = if written.len() < ANSWERS_AT_ONCE { lines.try_recv().ok() } else { None };
        }
        if out.flush().is_err() {
            return;
        }
        for done in written {
            let _ = done.send(());
        }
    }
}

#[cfg(unix)]
async fn read_from(input: impl AsyncRead + Unpin, lines: mpsc::Sender<Vec<u8>>) {
    let mut input = tokio::io::BufReader::new(input);
    loop {
        let mut line = Vec::new();
        match input.read_until(b'\n', &mut line).await {
            Ok(size) if size > 0 && lines.send(line).await.is_ok() => {}
            _ => return,
        }
    }
}

#[cfg(unix)]
async fn write_to(mut out: impl AsyncWrite + Unpin, mut lines: UnboundedReceiver<Line>) {
    let mut ready = Vec::new();
    while lines.recv_many(&mut ready, ANSWERS_AT_ONCE).await > 0 {
        let all: String = ready.iter().map(|(line, _)| line.as_str()).collect();
        if out.write_all(all.as_bytes()).await.is_err() {
            return;
        }
        for (_, done) in ready.drain(..) {
            let _ = done.send(());
        }
    }
}

#[cfg(unix)]
pub async fn share(server: Rc<Server>, home: PathBuf, keep: bool) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let bad = |e: std::io::Error| format!("The socket cannot be opened: {e}.");
    let _ = std::fs::remove_file(SOCKET);
    let listener = tokio::net::UnixListener::bind(SOCKET).map_err(bad)?;
    std::fs::set_permissions(SOCKET, std::fs::Permissions::from_mode(0o600)).map_err(bad)?;
    let (open, left) = (Rc::new(Cell::new(0)), Rc::new(Notify::new()));
    loop {
        let socket = tokio::select! {
            got = listener.accept() => match got {
                Ok((socket, _)) => socket,
                Err(e) => {
                    crate::warning!("[Pipe] A program cannot be connected: {e}");
                    pause(PIPE_LOOK_EVERY).await;
                    continue;
                }
            },
            _ = left.notified() => continue,
            _ = pause(SHARED_STAY), if open.get() == 0 && !keep => break,
        };
        open.set(open.get() + 1);
        crate::info!("[Pipe] A program has connected. {} are here now.", open.get());
        let (server, home, open, left) = (server.clone(), home.clone(), open.clone(), left.clone());
        tokio::task::spawn_local(async move {
            let (input, output) = socket.into_split();
            let (out, lines) = unbounded_channel();
            let (tx, given) = mpsc::channel(LINES_WAITING);
            let (reads, writes) = (tokio::task::spawn_local(read_from(input, tx)), tokio::task::spawn_local(write_to(output, lines)));
            Pipe::over(server, home, out, true).answer_all(given).await;
            reads.abort();
            writes.abort();
            open.set(open.get() - 1);
            crate::info!("[Pipe] A program has left. {} are here now.", open.get());
            left.notify_one();
        });
    }
    let _ = std::fs::remove_file(SOCKET);
    Ok(())
}

#[cfg(not(unix))]
pub async fn share(_: Rc<Server>, _: PathBuf, _: bool) -> Result<(), String> {
    Err("This system cannot share one engine. Use pipe instead.".into())
}

pub enum Talk {
    Inside(mpsc::Sender<Vec<u8>>, UnboundedReceiver<Line>),
    #[cfg(unix)]
    Socket(tokio::io::BufReader<tokio::net::UnixStream>),
}

impl Talk {
    pub async fn reach() -> Option<Self> {
        #[cfg(unix)]
        return tokio::net::UnixStream::connect(SOCKET).await.ok().map(|socket| Talk::Socket(tokio::io::BufReader::new(socket)));
        #[cfg(not(unix))]
        None
    }

    pub fn inside(server: Rc<Server>, home: PathBuf) -> (Rc<Pipe>, Self) {
        let ((out, lines), (tx, given)) = (unbounded_channel(), mpsc::channel(LINES_WAITING));
        let pipe = Pipe::over(server, home, out, false);
        let work = pipe.clone();
        tokio::task::spawn_local(async move { work.answer_all(given).await });
        (pipe, Talk::Inside(tx, lines))
    }

    pub async fn ask(&mut self, mut request: Value) -> Value {
        request["id"] = 1.into();
        let line = format!("{request}\n").into_bytes();
        let answer = match self {
            Talk::Inside(tx, lines) => {
                let _ = tx.send(line).await;
                lines.recv().await.map(|(line, done)| {
                    let _ = done.send(());
                    line
                })
            }
            #[cfg(unix)]
            Talk::Socket(socket) => {
                let mut answer = String::new();
                let sent = socket.get_mut().write_all(&line).await.is_ok();
                (sent && socket.read_line(&mut answer).await.is_ok_and(|size| size > 0)).then_some(answer)
            }
        };
        answer.and_then(|line| serde_json::from_str(&line).ok()).unwrap_or_default()
    }
}

impl Pipe {
    fn over(server: Rc<Server>, home: PathBuf, out: UnboundedSender<Line>, is_shared: bool) -> Rc<Self> {
        let turns = Semaphore::new(PIPE_REQUESTS_AT_ONCE as usize);
        Rc::new(Pipe { server, home, out, is_shared, is_broken: Cell::new(false), is_ending: Cell::new(false), cut_at: Cell::new(None), broken: Notify::new(), turns, reading: RefCell::default(), loading: RefCell::default() })
    }

    pub fn new(server: Rc<Server>, home: PathBuf) -> Rc<Self> {
        let (out, lines) = unbounded_channel();
        std::thread::spawn(move || write(lines));
        Pipe::over(server, home, out, false)
    }

    pub async fn serve(self: &Rc<Self>) {
        let (tx, lines) = mpsc::channel(LINES_WAITING);
        std::thread::spawn(move || read(tx));
        self.answer_all(lines).await;
    }

    async fn answer_all(self: &Rc<Self>, mut lines: mpsc::Receiver<Vec<u8>>) {
        loop {
            let line = tokio::select! {
                line = lines.recv() => line,
                _ = self.broken.notified() => break,
            };
            let Some(line) = line else { break };
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            tokio::select! {
                turn = self.turns.acquire() => turn.map(SemaphorePermit::forget).unwrap_or_default(),
                _ = self.broken.notified() => break,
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
        self.is_ending.set(true);
        let began = utils::now();
        loop {
            let now = utils::now();
            if !self.is_shared && self.cut_at.get().is_none() && now - HEARD_AT.get().max(began) > ALONE_FOR {
                let left = PIPE_REQUESTS_AT_ONCE as usize - self.turns.available_permits();
                crate::notice!("[Pipe] The input has ended, and there has been no connection to Telegram for {ALONE_FOR:.0} s. {left} requests are given up.");
                self.server.app.accounts.borrow().values().for_each(|a| a.close());
                self.cut_at.set(Some(now));
            }
            if self.cut_at.get().is_some_and(|at| now - at > LAST_ANSWERS) {
                return;
            }
            let is_read = |id: &i64| self.reading.borrow().contains_key(id);
            self.server.app.accounts.borrow().values().filter(|a| !self.is_shared || is_read(&a.id)).for_each(|a| updates::end_reading(a));
            let nobody_reads = self.is_broken.get() || !self.is_shared && system::nobody_reads();
            if nobody_reads || self.turns.available_permits() == PIPE_REQUESTS_AT_ONCE as usize && (!self.is_shared || self.reading.borrow().is_empty()) {
                return;
            }
            tokio::select! {
                _ = self.turns.acquire_many(PIPE_REQUESTS_AT_ONCE), if !self.is_shared => return,
                _ = pause(PIPE_LOOK_EVERY) => {}
            }
        }
    }

    async fn say(&self, line: String) -> bool {
        let (done, written) = oneshot::channel();
        let good = self.out.send((line, done)).is_ok() && written.await.is_ok();
        if !good {
            self.is_broken.set(true);
            self.broken.notify_one();
        }
        good
    }

    async fn request(self: &Rc<Self>, line: &[u8]) {
        let (id, result) = match serde_json::from_slice(line) {
            Ok(Value::Object(mut given)) => {
                let id = given.remove("id").unwrap_or_default();
                let done = alone(self.server.clone(), self.clone().answer(id.to_string(), given)).await;
                (id, done)
            }
            Ok(_) => (Value::Null, Err(ApiError::bad("a request must be a JSON object."))),
            Err(e) => (Value::Null, Err(ApiError::bad(format!("can't parse the JSON of the request: {e}.")))),
        };
        if let Err(e) = &result {
            crate::log_at!(if e.told { log::DEBUG } else { log::INFO }, "[Pipe] A request failed: {} {}", e.code, e.text);
        }
        self.say(format!("{{\"id\":{id},{}\n", &body_of(&result)[1..])).await;
    }

    async fn answer(self: Rc<Self>, id: String, mut given: Map<String, Value>) -> Result<String, ApiError> {
        let method = given.remove("method").and_then(|m| m.as_str().map(str::to_string)).ok_or_else(|| ApiError::bad("method not specified"))?;
        let account = given.remove("account").filter(|a| !a.is_null());
        let dc = given.remove("dc").filter(|dc| !dc.is_null());
        let is_told = given.remove("progress").and_then(|p| truth(&p)).unwrap_or(false);
        let all = match given.remove("params") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(all)) => all,
            Some(_) => return Err(ApiError::bad("params must be a JSON object.")),
        };
        if let Some(odd) = given.keys().next() {
            return Err(ApiError::bad(format!("a request has no field {odd}; parameters of the method belong in params.")));
        }
        let (app, params) = (&self.server.app, Params { all, files: self.watched(&id, is_told) });
        if dc.is_some() && !method.starts_with("raw/") {
            return Err(ApiError::bad("only raw methods can go to a data center of your choice."));
        }
        if method.eq_ignore_ascii_case("login") {
            return signin::handle(app, &params).await.map(|v| v.to_string());
        }
        if let Some(method) = method.strip_prefix("admin/") {
            return admin::run(app, method, params, 0).await;
        }
        let me = self.account(account.as_ref())?;
        let _pass = me.enter()?;
        if let Some(method) = method.strip_prefix("raw/") {
            let known = |dc: &i32| (1..TEST_SERVERS).contains(dc) && book::is_home(beside(me.home(), *dc));
            let dc = dc.map(|dc| number(&dc).and_then(|n| i32::try_from(n).ok()).filter(known).ok_or_else(|| ApiError::bad(format!("there is no data center {dc}."))));
            return methods::raw(&me, method, params, dc.transpose()?).await;
        }
        if ["cancelTransfer", "cancelDownload"].iter().any(|name| method.eq_ignore_ascii_case(name)) {
            return self.cancel(&params).await;
        }
        let _loading = Loading::begin(&self, id, params.files.clone());
        let began = utils::now();
        match self.clone().own(&me, &method, &params).await {
            Some(done) => methods::noted(&me, &method, methods::shown(&params), began, done),
            None if ["logOut", "exportSessionString"].iter().any(|name| method.eq_ignore_ascii_case(name)) => Box::pin(self.leave(&me, &method, params)).await,
            None => methods::run(&me, &method, params).await,
        }
    }

    fn watched(&self, id: &str, is_told: bool) -> Files {
        if !is_told {
            return Files::default();
        }
        let (out, id) = (self.out.clone(), id.to_string());
        let tell = move |done, total| {
            let _ = out.send((format!("{{\"id\":{id},\"progress\":{{\"done\":{done},\"total\":{total}}}}}\n"), oneshot::channel().0));
        };
        Rc::new(Attached { watch: Watch::telling(tell), ..Attached::default() })
    }

    async fn own(self: Rc<Self>, me: &Rc<Account>, method: &str, params: &Params) -> Option<Result<String, ApiError>> {
        Some(match method.to_ascii_lowercase().as_str() {
            "receiveupdates" => self.receive(me.clone(), params).await,
            "runhandler" => run_handler(me.clone(), params).await,
            "downloadfile" => params.files.watch.unless_stopped("download", self.load(me, params)).await,
            "downloadpart" => load_part(me, params).await,
            "uploadfile" => send_file(me, params).await,
            "uploadpart" => send_part(me, params).await,
            _ => return None,
        })
    }

    async fn leave(&self, me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
        let wanted = self.reading.borrow_mut().remove(&me.id);
        let done = methods::run(me, method, params).await;
        if let Some(wanted) = wanted.filter(|_| !me.closed.get()) {
            self.reading.borrow_mut().insert(me.id, wanted);
        }
        done
    }

    fn account(&self, wanted: Option<&Value>) -> Result<Rc<Account>, ApiError> {
        let all = self.server.app.accounts.borrow();
        let found = match wanted {
            Some(id) => all.values().find(|a| Some(a.id) == number(id)),
            None if all.len() > 1 => return Err(ApiError::bad("account not specified; several are logged in.")),
            None => all.values().next(),
        };
        found.cloned().ok_or_else(|| ApiError::new(401, "Unauthorized: the account is not logged in; use the method login."))
    }

    async fn receive(self: Rc<Self>, me: Rc<Account>, params: &Params) -> Result<String, ApiError> {
        if me.inbox.borrow().hook.is_some() {
            return Err(updates::hook_is_set());
        }
        let wanted = Wanted { kinds: methods::allowed(params)?, handlers: params.whole("handlers")?, patience: params.real("patience").unwrap_or(0.0) };
        self.apply(&me, &wanted)?;
        if params.flag("skip_waiting") {
            updates::skip(&me);
        }
        let how = wanted.handlers.as_ref().and_then(Value::as_array).map_or("everything it wants".into(), |all| format!("{} handlers", all.len()));
        crate::info!("[{}] A program receives the updates with {how}; {} are waiting.", me.id, me.inbox.borrow().waiting());
        if self.reading.borrow_mut().insert(me.id, wanted).is_none() {
            tokio::task::spawn_local(self.hand_over(me.clone()));
        }
        updates::placed(&me).await;
        Ok("true".into())
    }

    fn apply(&self, me: &Rc<Account>, wanted: &Wanted) -> Result<(), ApiError> {
        if let Some(given) = &wanted.handlers {
            let (out, id) = (self.out.clone(), me.id);
            let failed = move |e: &ApiError| {
                let _ = out.send((format!("{{\"account\":{id},{}\n", &body_of(&Err(e.clone()))[1..]), oneshot::channel().0));
            };
            let handlers = Handlers::read(given, wanted.patience, Box::new(failed))?;
            me.inbox.borrow_mut().use_handlers(handlers);
            return Ok(());
        }
        let mut inbox = me.inbox.borrow_mut();
        inbox.handlers = None;
        if let Some(kinds) = &wanted.kinds {
            inbox.allow(kinds.clone());
        }
        Ok(())
    }

    fn line(&self, me: &Rc<Account>, id: i64, update: &str) -> Option<String> {
        if me.inbox.borrow().handlers.is_none() {
            return Some(format!("{{\"account\":{},\"update\":{update}}}\n", me.id));
        }
        let told = updates::told(me, id, update);
        (!told.is_empty()).then(|| format!("{{\"account\":{},\"for\":{told:?},\"update\":{update}}}\n", me.id))
    }

    fn trouble(&self, id: i64, e: ApiError) -> String {
        format!("{{\"account\":{id},{}\n", &body_of(&Err(e))[1..])
    }

    async fn hand_over(self: Rc<Self>, me: Rc<Account>) {
        let id = me.id;
        self.read_on(me).await;
        crate::info!("[{id}] The program receives no more updates.");
        self.reading.borrow_mut().remove(&id);
    }

    async fn read_on(self: &Rc<Self>, mut me: Rc<Account>) {
        let (mut offset, mut turns, mut last) = (0, FREE_TURNS, utils::now());
        loop {
            let now = utils::now();
            turns = (turns + (now - last) * TURNS_A_SECOND).min(FREE_TURNS) - 1.0;
            last = now;
            if turns < 0.0 {
                pause(-turns / TURNS_A_SECOND).await;
            }
            match updates::next(&me, offset, UPDATES_AT_ONCE, PIPE_WAIT, None, true).await {
                Ok((to, found)) => {
                    if !found.is_empty() {
                        crate::debug!("[{}] {} updates go to the program; the last is {to}.", me.id, found.len());
                    }
                    let lines: String = found.iter().filter_map(|(id, update)| self.line(&me, *id, update)).collect();
                    if !lines.is_empty() && !self.say(lines).await {
                        return;
                    }
                    offset = to + 1;
                }
                Err(e) if e.code == 409 => {
                    if self.is_shared && !self.is_ending.get() {
                        self.say(self.trouble(me.id, e)).await;
                    }
                    return;
                }
                Err(e) if e.code == 401 => match self.account(Some(&me.id.into())) {
                    Ok(new) if !Rc::ptr_eq(&new, &me) => {
                        let wanted = self.reading.borrow().get(&me.id).cloned().unwrap_or_default();
                        let _ = self.apply(&new, &wanted);
                        me = new;
                    }
                    _ => {
                        if self.is_shared && !self.is_ending.get() && self.reading.borrow().contains_key(&me.id) {
                            self.say(self.trouble(me.id, e)).await;
                        }
                        return;
                    }
                },
                Err(e) => {
                    let rest = if e.code == 503 { 0.0 } else { PIPE_WAIT };
                    if !self.say(self.trouble(me.id, e)).await {
                        return;
                    }
                    pause(rest).await;
                }
            }
        }
    }

    async fn cancel(&self, params: &Params) -> Result<String, ApiError> {
        let id = params.whole("id")?.ok_or_else(|| ApiError::bad("id not specified"))?;
        let found = self.loading.borrow().get(&id.to_string()).cloned();
        Ok(match found {
            Some(files) => files.watch.stop().await.to_string(),
            None => "false".into(),
        })
    }

    async fn load(&self, me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
        let file = media::wanted(me, params)?;
        let path = self.home.join(params.text("path").ok_or_else(|| ApiError::bad("path not specified"))?);
        let watch = &params.files.watch;
        watch.expect(file.size.max(0) as u64);
        let found = download::whole(me, file).await?;
        let part = Part::of(&path);
        let size = save(&part.0, found, watch).await.and_then(|size| std::fs::rename(&part.0, &path).map(|_| size));
        let size = size.map_err(|e| ApiError::bad(format!("{} cannot be written: {e}.", path.display())))?;
        watch.finish();
        Ok(json!({ "path": path.to_string_lossy(), "file_size": size }).to_string())
    }
}

async fn send_file(me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
    match media::source(me, params, "file").await? {
        Some(Source::New(given)) => Ok(json!({ "input_file": upload(me, &given, params.watch()).await? }).to_string()),
        _ => Err(ApiError::bad("file must be a new file.")),
    }
}

async fn load_part(me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
    let file = media::wanted(me, params)?;
    let size = file.size.max(0) as u64;
    let from = match params.precise("offset")?.unwrap_or(0) {
        offset @ 0.. => offset as u64,
        _ if size == 0 => return Err(ApiError::bad("the size of this file is not known, so it cannot be read from its end.")),
        offset => size.saturating_sub(offset.unsigned_abs()),
    };
    let most = match params.precise("limit")? {
        Some(..=0) => return Err(ApiError::bad("limit must be at least 1.")),
        limit => limit.map_or(DOWNLOAD_PART, |limit| (limit as u64).min(DOWNLOAD_PART)),
    };
    let end = from.saturating_add(most);
    let data = download::piece(me, file, from..if size > 0 { end.min(size) } else { end }).await?;
    let size = if size > 0 { format!(",\"file_size\":{size}") } else { String::new() };
    Ok(format!("{{\"data\":\"{}\"{size}}}", base64_of(&data)))
}

async fn send_part(me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
    let missing = |name: &str| ApiError::bad(format!("{name} not specified"));
    let piece = Piece {
        id: params.int("upload_id").filter(|id| *id != 0).ok_or_else(|| missing("upload_id"))?,
        number: params.int("part").and_then(|n| u32::try_from(n).ok()).ok_or_else(|| missing("part"))?,
        data: params.get("data").and_then(Value::as_str).and_then(from_base64).ok_or_else(|| ApiError::bad("data must be Base64."))?,
        file_size: params.int("file_size").and_then(|n| u64::try_from(n).ok()),
        name: params.whole_text("name").unwrap_or_default(),
    };
    upload::piece(me, piece).await.map(|done| done.to_string())
}

async fn run_handler(me: Rc<Account>, params: &Params) -> Result<String, ApiError> {
    let handlers = me.inbox.borrow().handlers.clone().map(|h| h.1);
    let found = handlers.and_then(|all| all.one(params.int("handler").unwrap_or(0)).map(|one| (all, one)));
    let (all, one) = found.ok_or_else(|| ApiError::bad("handler not found"))?;
    updates::carry_out(&me, &all, &one, params.whole("update")?.unwrap_or_default()).await;
    Ok("true".into())
}

async fn save(path: &Path, found: Found, watch: &Watch) -> std::io::Result<u64> {
    let mut file = File::create(path)?;
    let mut size = 0;
    let mut add = |data: Bytes| {
        size += data.len() as u64;
        file.write_all(&data).inspect(|()| watch.add(data.len() as u64))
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
