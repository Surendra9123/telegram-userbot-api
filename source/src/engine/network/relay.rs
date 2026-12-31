// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::dial::pair;
use super::proxy::Proxy;
use crate::constants::relay::{ANSWER_LIMIT, BIGGEST_FRAME, BYE, CLOSE, CONTROL, CREDIT, CREDIT_LIMIT, DATA, GRANT, HEAD, HELLO, LAST_CALL, NOTHING, OPEN, PIECE, PIECES, PING, POLL, PONG, PURPOSE, REFUSING, SESSION, STREAM, TRIES, WELCOME, WELCOME_LIMIT, WINDOW};
use crate::constants::network::SECRET_IN_DOUBT;
use crate::engine::Failure;
use crate::utils::web::{Address, Line, Trust};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::header::CONTENT_TYPE;
use ring::hmac;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;
use tokio::sync::Notify;

fn down(why: impl std::fmt::Display) -> Failure {
    Failure::down(format!("the web proxy cannot be used: {why}"))
}

struct Caller {
    address: Address,
    trust: Rc<Trust>,
    line: Option<Line>,
}

struct Reply {
    status: u16,
    cursor: Option<u64>,
    body: Bytes,
}

impl Caller {
    async fn once(&mut self, method: &str, path: &str, body: &Bytes) -> Result<Reply, String> {
        if self.line.as_ref().is_none_or(Line::is_closed) {
            self.line = Some(self.address.open(None, &self.trust, None).await?.0);
        }
        let line = self.line.as_mut().ok_or("no connection")?;
        let kind = if path == SESSION { "application/json" } else { "application/octet-stream" };
        let ask = self.address.on(path).request(method).header(CONTENT_TYPE, kind).body(Full::new(body.clone())).map_err(|e| e.to_string())?;
        line.ready().await.map_err(|e| e.to_string())?;
        let answer = line.send_request(ask).await.map_err(|e| e.to_string())?;
        let status = answer.status().as_u16();
        let cursor = answer.headers().get("x-cursor").and_then(|v| v.to_str().ok()?.parse().ok());
        let body = http_body_util::Limited::new(answer.into_body(), BIGGEST_FRAME * 8).collect().await.map_err(|e| e.to_string())?.to_bytes();
        Ok(Reply { status, cursor, body })
    }

    async fn call(&mut self, method: &str, path: &str, body: Vec<u8>, limit: f64) -> Result<Reply, Failure> {
        let (body, mut last) = (Bytes::from(body), String::new());
        for _ in 0..TRIES {
            match tokio::time::timeout(Duration::from_secs_f64(limit), self.once(method, path, &body)).await {
                Ok(Ok(reply)) => return Ok(reply),
                Ok(Err(e)) => last = e,
                Err(_) => last = "it did not answer in time".into(),
            }
            self.line = None;
        }
        Err(down(last))
    }
}

fn frame(kind: u8, stream: u32, body: &[u8]) -> Vec<u8> {
    [&((kind as u32) << 24 | stream).to_be_bytes()[..], &(body.len() as u32).to_be_bytes(), body].concat()
}

fn frames(data: &[u8]) -> Result<Vec<(u8, u32, &[u8])>, Failure> {
    let (mut out, mut at) = (Vec::new(), 0);
    let number = |at: usize| data.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    while at < data.len() {
        let (Some(head), Some(size)) = (number(at), number(at + 4)) else { return Err(down("it sent a damaged frame")) };
        let body = data.get(at + HEAD..at + HEAD + size as usize).filter(|b| b.len() <= BIGGEST_FRAME).ok_or_else(|| down("it sent a damaged frame"))?;
        out.push(((head >> 24) as u8, head & 0xff_ffff, body));
        at += HEAD + size as usize;
    }
    Ok(out)
}

struct Shared {
    path: String,
    credit: Cell<usize>,
    room: Cell<usize>,
    owed: Cell<usize>,
    notes: RefCell<Vec<u8>>,
    news: Notify,
}

impl Shared {
    fn note(&self, frame: &[u8]) {
        self.notes.borrow_mut().extend_from_slice(frame);
        self.news.notify_one();
    }

    async fn send(&self, up: &mut Caller, number: &mut u64, body: Vec<u8>) -> Result<(), Failure> {
        let reply = up.call("POST", &format!("{}/up?seq={number}", self.path), body, ANSWER_LIMIT).await?;
        *number += 1;
        if reply.status == 200 { Ok(()) } else { Err(down(format!("it answered with status {}", reply.status))) }
    }

    async fn poll(&self, from: &mut Caller, cursor: &mut u64) -> Result<Bytes, Failure> {
        let path = format!("{}/down?cursor={cursor}&wait={}", self.path, POLL * 1000.0);
        let reply = from.call("GET", &path, Vec::new(), POLL + ANSWER_LIMIT).await?;
        *cursor = reply.cursor.unwrap_or(*cursor);
        match reply.status {
            200 => Ok(reply.body),
            NOTHING => Ok(Bytes::new()),
            status => Err(down(format!("it answered with status {status}"))),
        }
    }

    async fn upwards(&self, up: &mut Caller, mut number: u64, mut from: OwnedReadHalf) -> Result<(), Failure> {
        let mut piece = vec![0; PIECE];
        loop {
            let credit = self.credit.get();
            let mut body = Vec::new();
            tokio::select! {
                got = from.read(&mut piece[..credit.min(PIECE)]), if credit > 0 => match got.map_err(down)? {
                    0 => return Ok(()),
                    n => {
                        self.credit.set(credit - n);
                        body = frame(DATA, STREAM, &piece[..n]);
                    }
                },
                _ = self.news.notified() => {}
                _ = crate::engine::pause(CREDIT_LIMIT), if credit == 0 => return Err(down("it takes no more data")),
            }
            for _ in 1..PIECES {
                let credit = self.credit.get();
                let Ok(n @ 1..) = from.try_read(&mut piece[..credit.min(PIECE)]) else { break };
                self.credit.set(credit - n);
                body.extend(frame(DATA, STREAM, &piece[..n]));
            }
            body.append(&mut self.notes.borrow_mut());
            if !body.is_empty() {
                self.send(up, &mut number, body).await?;
            }
        }
    }

    async fn downwards(&self, from: &mut Caller, mut cursor: u64, mut to: OwnedWriteHalf) -> Result<(), Failure> {
        loop {
            let data = self.poll(from, &mut cursor).await?;
            for (kind, stream, body) in frames(&data)? {
                match (kind, stream) {
                    (DATA, STREAM) => {
                        self.room.set(self.room.get().checked_sub(body.len()).ok_or_else(|| down("it sent more than allowed"))?);
                        to.write_all(body).await.map_err(down)?;
                        self.owed.set(self.owed.get() + body.len());
                        if self.owed.get() >= GRANT {
                            let owed = self.owed.replace(0);
                            self.room.set(self.room.get() + owed);
                            self.note(&frame(WINDOW, STREAM, &(owed as u32).to_be_bytes()));
                        }
                    }
                    (WINDOW, STREAM) => {
                        let more: [u8; 4] = body.try_into().map_err(|_| down("it sent a damaged frame"))?;
                        self.credit.set(self.credit.get() + u32::from_be_bytes(more) as usize);
                        self.news.notify_one();
                    }
                    (PING, CONTROL) => self.note(&frame(PONG, CONTROL, body)),
                    (CLOSE, STREAM) | (BYE, CONTROL) => return Ok(()),
                    _ => {}
                }
            }
        }
    }
}

pub async fn open(proxy: &Proxy, trust: &Rc<Trust>) -> Result<TcpStream, Failure> {
    let secret = proxy.secret.as_ref().ok_or_else(|| down("it has no secret"))?;
    let address = Address::parse(&format!("https://{}:{}", proxy.host, proxy.port)).map_err(down)?;
    let caller = || Caller { address: address.clone(), trust: trust.clone(), line: None };
    let (mut up, mut from) = (caller(), caller());
    let key = [if secret.padded { &[0xdd][..] } else { &[] }, &secret.key].concat();
    let (session, purpose) = match proxy.path.as_str() {
        "" => (SESSION.to_string(), format!("{PURPOSE}1\n{}", proxy.host)),
        path => (format!("/{path}{SESSION}"), format!("{PURPOSE}2\n{}\n{path}", proxy.host)),
    };
    let proof = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, &key), purpose.as_bytes());
    let ask = json!({ "bridge": URL_SAFE_NO_PAD.encode(proof) }).to_string();
    let reply = up.call("POST", &session, ask.into_bytes(), ANSWER_LIMIT).await?;
    if reply.status != 200 {
        let why = down(format!("it answered with status {}; {SECRET_IN_DOUBT}", reply.status));
        return Err(if REFUSING.contains(&reply.status) { Failure::Barred(why.to_string(), true) } else { why });
    }
    let about: Value = serde_json::from_slice(&reply.body).map_err(down)?;
    let id = about["id"].as_str().filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))).ok_or_else(|| down("it named no session"))?;
    let shared = Shared {
        path: format!("{session}/{id}"),
        credit: Cell::new(CREDIT),
        room: Cell::new(CREDIT),
        owed: Cell::new(0),
        notes: RefCell::default(),
        news: Notify::new(),
    };
    let (mut number, mut cursor) = (0, about["cursor"].as_u64().unwrap_or(0));
    shared.send(&mut up, &mut number, frame(HELLO, CONTROL, &[1])).await?;
    let end = crate::utils::now() + WELCOME_LIMIT;
    loop {
        let data = shared.poll(&mut from, &mut cursor).await?;
        let found = frames(&data)?;
        if found.iter().any(|f| f.0 == WELCOME) {
            break;
        }
        if found.iter().any(|f| f.0 == BYE) || crate::utils::now() > end {
            return Err(down("it did not welcome this connection"));
        }
    }
    shared.send(&mut up, &mut number, frame(OPEN, STREAM, &[])).await?;
    let (ours, theirs) = pair().await.map_err(down)?;
    let (read, write) = theirs.into_split();
    tokio::task::spawn_local(async move {
        let done = tokio::select! {
            done = shared.upwards(&mut up, number, read) => done,
            done = shared.downwards(&mut from, cursor, write) => done,
        };
        if let Err(e) = done {
            crate::info!("[Telegram] {e}");
        }
        let mut last = caller_again(&up);
        let _ = last.call("DELETE", &shared.path, Vec::new(), LAST_CALL).await;
    });
    Ok(ours)
}

fn caller_again(like: &Caller) -> Caller {
    Caller { address: like.address.clone(), trust: like.trust.clone(), line: None }
}
