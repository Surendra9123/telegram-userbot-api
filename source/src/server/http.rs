// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::admin;
use crate::accounts::limits::Pass;
use crate::accounts::{signin, Account, ApiError, App};
use crate::engine::pause;
use crate::files::download::{self, Found, Piece};
use crate::files::source::{type_of, Data, Given, IN_MEMORY, Room, Spool};
use crate::methods::messages::media;
use crate::methods::params::{Files, Params};
use crate::methods;
use crate::utils::{self, log};
use bytes::Bytes;
use http_body_util::{BodyDataStream, BodyExt, Full, LengthLimitError, Limited};
use hyper::body::{Body, Frame, Incoming, SizeHint};
use hyper::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, EXPECT, HeaderMap, RANGE, RETRY_AFTER};
use hyper::http::request::Parts;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::IpAddr;
use std::ops::Range;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

const SMALL_BODY: usize = 64 << 10;
const MOST_PARTS: usize = 200;
const READ_AT_ONCE: usize = 64 << 10;
const REST_LIMIT: f64 = 10.0;
const TELL_EVERY: f64 = 60.0;
const HEAD_LIMIT: Duration = Duration::from_secs(500);
const LOGIN_LIMIT: Duration = Duration::from_secs(30);
const NO_ROOM: &[u8] = b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nRetry-After: 5\r\nConnection: close\r\n\r\n";

pub struct Server {
    pub app: Rc<App>,
    pub busy: Cell<usize>,
    pub open: RefCell<HashMap<IpAddr, usize>>,
    pub refused: Cell<(u64, f64)>,
}

struct Open(Rc<Server>, IpAddr);

impl Open {
    fn new(server: &Rc<Server>, from: IpAddr) -> Option<Self> {
        let place = match from.to_canonical() {
            IpAddr::V6(ip) if !ip.is_loopback() => IpAddr::V6((u128::from(ip) >> 64 << 64).into()),
            ip => ip,
        };
        let cfg = server.app.cfg();
        let mut open = server.open.borrow_mut();
        let (all, same) = (open.values().sum::<usize>() as u64, open.get(&place).map_or(0, |n| *n as u64));
        let many = |count: u64, most: u64| most > 0 && count >= most;
        if many(all, cfg.http_connections) || !place.is_loopback() && many(same, cfg.address_connections) {
            return None;
        }
        *open.entry(place).or_default() += 1;
        Some(Open(server.clone(), place))
    }
}

fn refused(server: &Server, from: IpAddr) {
    let (count, told_at) = server.refused.get();
    let is_due = utils::now() - told_at > TELL_EVERY;
    server.refused.set(if is_due { (0, utils::now()) } else { (count + 1, told_at) });
    if is_due {
        crate::warning!("[HTTP] too many connections are open, the one from {from} was refused, {count} others since the last time");
    } else {
        crate::debug!("[HTTP] too many connections are open, the one from {from} was refused");
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let mut open = self.0.open.borrow_mut();
        if let Some(count) = open.get_mut(&self.1) {
            *count -= 1;
            if *count == 0 {
                open.remove(&self.1);
            }
        }
    }
}

struct Busy(Rc<Server>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.busy.set(self.0.busy.get() - 1);
    }
}

pub async fn serve(server: Rc<Server>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, from)) => {
                let Some(open) = Open::new(&server, from.ip()) else {
                    refused(&server, from.ip());
                    let _ = stream.try_write(NO_ROOM);
                    continue;
                };
                tokio::task::spawn_local(connection(server.clone(), stream, open));
            }
            Err(e) => {
                crate::warning!("[HTTP] a connection could not be accepted: {e}");
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
}

async fn connection(server: Rc<Server>, stream: TcpStream, open: Open) {
    let _ = stream.set_nodelay(true);
    let from = open.1;
    let answer = hyper::service::service_fn(move |request| {
        let server = server.clone();
        async move { Ok::<_, Infallible>(respond(server, request, from).await) }
    });
    let done = hyper::server::conn::http1::Builder::new().timer(TokioTimer::new()).header_read_timeout(HEAD_LIMIT).max_buf_size(READ_AT_ONCE).serve_connection(TokioIo::new(stream), answer).await;
    if let Err(e) = done {
        crate::debug!("[HTTP] the connection from {from} ended: {e}");
    }
}

fn without_secrets(parts: &[&str]) -> String {
    let safe = |part: &&str| match part.strip_prefix("user").or_else(|| part.strip_prefix("bot")).unwrap_or(part).split_once(':') {
        Some((id, _)) => log::short(id),
        None if part.starts_with("admin") => "admin".into(),
        None => log::short(part),
    };
    parts.iter().map(safe).collect::<Vec<_>>().join("/")
}

async fn read_rest(head: &Parts, body: &mut Incoming, size: u64) {
    if head.headers.contains_key(EXPECT) && body.size_hint().lower() == size {
        return;
    }
    let rest = async { while let Some(Ok(_)) = body.frame().await {} };
    tokio::select! {
        _ = rest => {}
        _ = pause(REST_LIMIT) => {}
    }
}

async fn respond(server: Rc<Server>, request: Request<Incoming>, from: IpAddr) -> Response<Reply> {
    let began = utils::now();
    let (head, mut body) = request.into_parts();
    let size = body.size_hint().lower();
    let path = unescaped(head.uri.path());
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let result = match parts.first() {
        Some(&"file") => match file(&server.app, &parts[1..], &head).await {
            Ok(found) => {
                crate::debug!("[HTTP] {from} {} {}: {}", head.method, without_secrets(&parts), found.status());
                return found;
            }
            Err(e) => Err(e),
        },
        _ => answer(server, &parts, &head, &mut body).await,
    };
    let took = (utils::now() - began) * 1000.0;
    match &result {
        Ok(_) => crate::debug!("[HTTP] {from} {} {}: 200 in {took:.0} ms", head.method, without_secrets(&parts)),
        Err(e) => crate::log_at!(if e.told { log::DEBUG } else { log::INFO }, "[HTTP] {from} {} {}: {} {} in {took:.0} ms", head.method, without_secrets(&parts), e.code, e.text),
    }
    if result.is_err() && !body.is_end_stream() {
        read_rest(&head, &mut body, size).await;
    }
    let mut response = Response::builder().header(CONTENT_TYPE, "application/json");
    if let Err(e) = &result {
        response = response.status(StatusCode::from_u16(e.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
        if e.wait > 0 {
            response = response.header(RETRY_AFTER, e.wait);
        }
    }
    response.body(Reply::whole(body_of(&result).into())).unwrap_or_default()
}

pub fn body_of(result: &Result<String, ApiError>) -> String {
    match result {
        Ok(result) => format!("{{\"ok\":true,\"result\":{result}}}"),
        Err(e) => {
            let mut body = json!({ "ok": false, "error_code": e.code, "description": e.text });
            if e.wait > 0 {
                body["parameters"] = json!({ "retry_after": e.wait });
            }
            if e.unsure {
                body["parameters"]["outcome_unknown"] = true.into();
            }
            if !e.raw.is_empty() {
                body["telegram_error"] = e.raw.as_str().into();
            }
            body.to_string()
        }
    }
}

fn not_found() -> ApiError {
    ApiError::new(404, "Not Found")
}

pub fn unescaped(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let code = (bytes[i] == b'%').then(|| bytes.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        out.push(code.unwrap_or(bytes[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

async fn answer(server: Rc<Server>, parts: &[&str], head: &Parts, body: &mut Incoming) -> Result<String, ApiError> {
    let app = server.app.clone();
    let small = Room::small(SMALL_BODY);
    if parts == ["login"] {
        let params = tokio::time::timeout(LOGIN_LIMIT, params_of(head, body, small)).await.map_err(|_| ApiError::new(408, "Request Timeout"))??;
        return alone(server, async move { signin::handle(&app, &params).await.map(|v| v.to_string()) }).await;
    }
    let (first, rest) = parts.split_first().ok_or_else(not_found)?;
    if let (Some(key), [method]) = (first.strip_prefix("admin"), rest) {
        if !admin::may_enter(&app, key) {
            return Err(ApiError::new(401, "Unauthorized"));
        }
        let (method, open) = (method.to_string(), server.open.borrow().values().sum());
        let params = params_of(head, body, small).await?;
        return alone(server, async move { admin::run(&app, &method, params, open).await }).await;
    }
    let account = account_of(&app, first)?;
    let pass = account.enter()?;
    let (raw, method) = match rest {
        ["raw", method] => (true, method.to_string()),
        [method] => (false, method.to_string()),
        _ => return Err(not_found()),
    };
    let params = params_of(head, body, account.room()).await?;
    if raw {
        return alone(server, async move {
            let _pass = pass;
            methods::raw(&account, &method, params, None).await
        })
        .await;
    }
    if method.eq_ignore_ascii_case("getUpdates") {
        return methods::run(&account, &method, params).await;
    }
    alone(server, async move {
        let _pass = pass;
        methods::run(&account, &method, params).await
    })
    .await
}

pub fn alone(server: Rc<Server>, work: impl std::future::Future<Output = Result<String, ApiError>> + 'static) -> impl std::future::Future<Output = Result<String, ApiError>> {
    #[cfg(feature = "fake")]
    crate::checks::small(&work);
    server.busy.set(server.busy.get() + 1);
    let (busy, work) = (Busy(server), Box::pin(work));
    let task = tokio::task::spawn_local(async move {
        let _busy = busy;
        work.await
    });
    async { task.await.unwrap_or_else(|_| Err(ApiError::new(500, "Internal Server Error: the request failed inside the program"))) }
}

async fn params_of(head: &Parts, body: &mut Incoming, room: Room) -> Result<Params, ApiError> {
    if head.method != Method::GET && head.method != Method::POST {
        return Err(ApiError::new(405, "Method Not Allowed: use GET or POST"));
    }
    read_params(head.uri.query().unwrap_or(""), &head.headers, body, room).await
}

fn pairs(data: &[u8]) -> impl Iterator<Item = (String, Value)> + '_ {
    form_urlencoded::parse(data).map(|(k, v)| (k.into_owned(), Value::from(v.into_owned())))
}

fn too_large() -> ApiError {
    ApiError::new(413, "Request Entity Too Large")
}

pub async fn read_params(query: &str, headers: &HeaderMap, body: &mut Incoming, room: Room) -> Result<Params, ApiError> {
    let mut out = Params { all: pairs(query.as_bytes()).collect(), files: Files::default() };
    let kind = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("");
    let lower = kind.to_ascii_lowercase();
    if lower.starts_with("multipart/form-data") {
        let (all, files) = read_form(kind, body, room).await?;
        out.all.extend(all);
        out.files = Rc::new(files);
        return Ok(out);
    }
    let body = Limited::new(body, room.texts).collect().await.map_err(|e| match e.downcast_ref::<LengthLimitError>() {
        Some(_) => too_large(),
        None => ApiError::bad("the request ended too early"),
    })?;
    let body = body.to_bytes();
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(out);
    }
    if lower.starts_with("application/x-www-form-urlencoded") && body.first() != Some(&b'{') {
        out.all.extend(pairs(&body));
        return Ok(out);
    }
    match serde_json::from_slice(&body) {
        Ok(Value::Object(given)) => out.all.extend(given),
        Ok(_) => return Err(ApiError::bad("the body must be a JSON object")),
        Err(e) => return Err(ApiError::bad(format!("can't parse the JSON body: {e}"))),
    }
    Ok(out)
}

async fn read_form(kind: &str, body: &mut Incoming, room: Room) -> Result<(Map<String, Value>, HashMap<String, Given>), ApiError> {
    let wrong = |e: multer::Error| ApiError::bad(format!("the form cannot be read ({e})"));
    let mut form = multer::Multipart::new(BodyDataStream::new(body), multer::parse_boundary(kind).map_err(wrong)?);
    let (mut all, mut files, mut texts, mut memory, mut parts) = (Map::new(), HashMap::new(), 0, IN_MEMORY, 0);
    while let Some(mut field) = form.next_field().await.map_err(wrong)? {
        parts += 1;
        if parts > MOST_PARTS {
            return Err(too_large());
        }
        let name = field.name().unwrap_or("").to_string();
        let file = field.file_name().filter(|n| !n.is_empty()).map(str::to_string);
        let mime = field.content_type().map_or(String::new(), |m| m.to_string());
        let mut spool = Spool::new(room).within(if file.is_some() { memory } else { room.texts });
        while let Some(part) = field.chunk().await.map_err(wrong)? {
            if file.is_none() {
                texts += part.len();
                if texts > room.texts {
                    return Err(too_large());
                }
            }
            spool.add(&part).await?;
        }
        let data = spool.done().await?;
        if let (Some(_), Data::Memory(bytes)) = (&file, &data) {
            memory -= bytes.len().min(memory);
        }
        if let (None, Data::Memory(bytes)) = (&file, &data) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                all.insert(name, text.into());
                continue;
            }
        }
        files.insert(name, Given { name: file.unwrap_or_default(), mime, data });
    }
    Ok((all, files))
}

fn stretch(range: Option<&str>, size: u64) -> Result<Option<Range<u64>>, ()> {
    let Some((from, to)) = range.and_then(|r| r.trim().strip_prefix("bytes=")).filter(|r| !r.contains(',')).and_then(|r| r.split_once('-')) else { return Ok(None) };
    let found = match (from.trim().parse::<u64>().ok(), to.trim().parse::<u64>().ok()) {
        (Some(from), last) => from..last.map_or(size, |n| n.saturating_add(1).min(size)),
        (None, Some(last)) => size.saturating_sub(last)..size,
        (None, None) => return Ok(None),
    };
    if found.is_empty() { Err(()) } else { Ok(Some(found)) }
}

async fn file(app: &Rc<App>, parts: &[&str], head: &Parts) -> Result<Response<Reply>, ApiError> {
    let [token, _, name] = parts else { return Err(not_found()) };
    if head.method != Method::GET && head.method != Method::HEAD {
        return Err(ApiError::new(405, "Method Not Allowed: use GET"));
    }
    let me = account_of(app, token)?;
    let pass = me.enter()?;
    let file = media::file_id(&me, name.split('.').next().unwrap_or("")).map_err(|_| not_found())?;
    media::small_enough(&me, &file)?;
    let out = Response::builder().header(CONTENT_TYPE, type_of(file.ending()).unwrap_or("application/octet-stream"));
    let (whole, size) = match file.size as u64 {
        0 => match download::whole(&me, file.clone()).await? {
            Found::Whole(data) => (Some(data.clone()), data.len() as u64),
            Found::Flow(_) if head.method == Method::HEAD => return Ok(out.body(Reply::default()).unwrap_or_default()),
            Found::Flow(flow) => return Ok(out.body(Reply::Flow(flow, pass)).unwrap_or_default()),
        },
        size => (None, size),
    };
    let out = out.header(ACCEPT_RANGES, "bytes");
    let asked = head.headers.get(RANGE).and_then(|v| v.to_str().ok());
    let Ok(range) = stretch(asked, size) else {
        let out = out.status(StatusCode::RANGE_NOT_SATISFIABLE).header(CONTENT_RANGE, format!("bytes */{size}"));
        return Ok(out.body(Reply::whole(Bytes::new())).unwrap_or_default());
    };
    let mut out = match &range {
        Some(r) => out.status(StatusCode::PARTIAL_CONTENT).header(CONTENT_RANGE, format!("bytes {}-{}/{size}", r.start, r.end - 1)),
        None => out,
    };
    let range = range.unwrap_or(0..size);
    out = out.header(CONTENT_LENGTH, range.end - range.start);
    if head.method == Method::HEAD {
        return Ok(out.body(Reply::whole(Bytes::new())).unwrap_or_default());
    }
    let body = match whole {
        Some(data) => Reply::whole(data.slice(range.start as usize..range.end as usize)),
        None => match download::read(&me, file, range).await? {
            Found::Whole(data) => Reply::whole(data),
            Found::Flow(flow) => Reply::Flow(flow, pass),
        },
    };
    Ok(out.body(body).unwrap_or_default())
}

fn account_of(app: &App, name: &str) -> Result<Rc<Account>, ApiError> {
    let token = name.strip_prefix("user").or_else(|| name.strip_prefix("bot")).ok_or_else(not_found)?;
    app.accounts.borrow().get(token).cloned().ok_or_else(|| ApiError::new(401, "Unauthorized"))
}

pub enum Reply {
    Whole(Full<Bytes>),
    Flow(mpsc::Receiver<Piece>, #[allow(dead_code)] Pass),
}

impl Reply {
    fn whole(data: Bytes) -> Self {
        Reply::Whole(Full::new(data))
    }
}

impl Default for Reply {
    fn default() -> Self {
        Reply::whole(Bytes::new())
    }
}

impl Body for Reply {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        match self.get_mut() {
            Reply::Whole(data) => Pin::new(data).poll_frame(context).map(|f| f.map(|r| r.map_err(|e| match e {}))),
            Reply::Flow(flow, _) => flow.poll_recv(context).map(|p| p.map(|r| r.map(Frame::data))),
        }
    }

    fn is_end_stream(&self) -> bool {
        matches!(self, Reply::Whole(data) if data.is_end_stream())
    }

    fn size_hint(&self) -> SizeHint {
        match self {
            Reply::Whole(data) => data.size_hint(),
            Reply::Flow(..) => SizeHint::default(),
        }
    }
}
