// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::proxy::{Kind, Proxy};
use super::{relay, Address};
use crate::engine::Failure;
use crate::utils::web::{Trust, INSIDE};
use base64::Engine;
use std::cell::RefCell;
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{lookup_host, TcpListener, TcpStream};

const LONGEST_ANSWER: usize = 8192;
const NAME_KEPT_FOR: f64 = 300.0;
const NAMES_KEPT: usize = 200;
const SOCKS4_GRANTED: u8 = 90;
const SOCKS5_REASONS: [&str; 9] = [
    "",
    "it failed",
    "its rules do not allow the connection",
    "Telegram's network cannot be reached",
    "Telegram's server cannot be reached",
    "Telegram's server refused the connection",
    "it took too long",
    "it cannot connect to other servers",
    "it cannot reach this kind of address",
];

thread_local! {
    static NAMES: RefCell<HashMap<(String, u16), (Vec<SocketAddr>, f64)>> = RefCell::default();
}

trait Both: AsyncRead + AsyncWrite + Unpin {}
impl<T: AsyncRead + AsyncWrite + Unpin> Both for T {}

fn down(why: impl std::fmt::Display) -> Failure {
    Failure::down(format!("the proxy cannot be used: {why}"))
}

pub async fn pair() -> std::io::Result<(TcpStream, TcpStream)> {
    let door = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).await?;
    let ours = TcpStream::connect(door.local_addr()?).await?;
    loop {
        let (theirs, from) = door.accept().await?;
        if from == ours.local_addr()? {
            ours.set_nodelay(true)?;
            theirs.set_nodelay(true)?;
            return Ok((ours, theirs));
        }
    }
}

async fn look_up(host: &str, port: u16) -> Result<Vec<SocketAddr>, Failure> {
    let (place, now) = ((host.to_string(), port), crate::utils::now());
    let known = NAMES.with_borrow(|names| names.get(&place).cloned());
    if let Some((found, _)) = known.as_ref().filter(|k| now < k.1) {
        return Ok(found.clone());
    }
    match (lookup_host((host, port)).await, known) {
        (Ok(found), _) => {
            let found: Vec<SocketAddr> = found.collect();
            NAMES.with_borrow_mut(|names| {
                if names.len() >= NAMES_KEPT {
                    names.clear();
                }
                names.insert(place, (found.clone(), now + NAME_KEPT_FOR));
            });
            Ok(found)
        }
        (Err(_), Some((found, _))) => Ok(found),
        (Err(e), None) => Err(down(e)),
    }
}

fn look_up_again(host: &str, port: u16) {
    NAMES.with_borrow_mut(|names| names.get_mut(&(host.to_string(), port)).map(|known| known.1 = 0.0));
}

async fn reach(proxy: &Proxy, trust: &Trust) -> Result<TcpStream, Failure> {
    let found = look_up(&proxy.host, proxy.port).await?;
    let allowed: Vec<SocketAddr> = found.iter().copied().filter(|a| trust.allows(a.ip())).collect();
    if allowed.is_empty() {
        return Err(down(if found.is_empty() { "its name leads nowhere" } else { INSIDE }));
    }
    look_up_again(&proxy.host, proxy.port);
    let stream = TcpStream::connect(&allowed[..]).await.map_err(down)?;
    NAMES.with_borrow_mut(|names| names.get_mut(&(proxy.host.clone(), proxy.port)).map(|known| known.1 = crate::utils::now() + NAME_KEPT_FOR));
    let _ = stream.set_nodelay(true);
    Ok(stream)
}

async fn socks4(line: &mut impl Both, proxy: &Proxy, to: SocketAddr) -> Result<(), Failure> {
    let IpAddr::V4(ip) = to.ip() else { return Err(down("SOCKS4 knows no IPv6")) };
    let user = proxy.login.as_ref().map_or("", |l| &l.0);
    let ask = [&[4, 1][..], &to.port().to_be_bytes(), &ip.octets(), user.as_bytes(), &[0]].concat();
    line.write_all(&ask).await.map_err(down)?;
    let mut answer = [0; 8];
    line.read_exact(&mut answer).await.map_err(down)?;
    if answer[1] == SOCKS4_GRANTED { Ok(()) } else { Err(down(format!("it refused the connection with code {}", answer[1]))) }
}

async fn socks5(line: &mut impl Both, proxy: &Proxy, to: SocketAddr) -> Result<(), Failure> {
    let offer: &[u8] = if proxy.login.is_some() { &[5, 2, 0, 2] } else { &[5, 1, 0] };
    line.write_all(offer).await.map_err(down)?;
    let mut answer = [0; 2];
    line.read_exact(&mut answer).await.map_err(down)?;
    match (answer, &proxy.login) {
        ([5, 0], _) => {}
        ([5, 2], Some((user, password))) => {
            let login = [&[1, user.len() as u8][..], user.as_bytes(), &[password.len() as u8], password.as_bytes()].concat();
            line.write_all(&login).await.map_err(down)?;
            line.read_exact(&mut answer).await.map_err(down)?;
            if answer[1] != 0 {
                return Err(down("it refused the username and password"));
            }
        }
        ([5, _], None) => return Err(down("it wants a username and password")),
        _ => return Err(down("it is no SOCKS5 proxy")),
    }
    let ip = match to.ip() {
        IpAddr::V4(ip) => [&[1][..], &ip.octets()].concat(),
        IpAddr::V6(ip) => [&[4][..], &ip.octets()].concat(),
    };
    line.write_all(&[&[5, 1, 0][..], &ip, &to.port().to_be_bytes()].concat()).await.map_err(down)?;
    let mut head = [0; 5];
    line.read_exact(&mut head).await.map_err(down)?;
    if head[1] != 0 {
        return Err(down(SOCKS5_REASONS.get(head[1] as usize).unwrap_or(&"it refused the connection")));
    }
    let left = match head[3] {
        1 => 4 + 1,
        4 => 16 + 1,
        3 => head[4] as usize + 2,
        _ => return Err(down("it is no SOCKS5 proxy")),
    };
    line.read_exact(&mut vec![0; left]).await.map(|_| ()).map_err(down)
}

async fn tunnel(line: &mut impl Both, proxy: &Proxy, to: SocketAddr) -> Result<(), Failure> {
    let mut ask = format!("CONNECT {to} HTTP/1.1\r\nHost: {to}\r\n");
    if let Some((user, password)) = &proxy.login {
        let login = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
        ask.push_str(&format!("Proxy-Authorization: Basic {login}\r\n"));
    }
    ask.push_str("\r\n");
    line.write_all(ask.as_bytes()).await.map_err(down)?;
    line.flush().await.map_err(down)?;
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") && !answer.ends_with(b"\n\n") {
        if answer.len() > LONGEST_ANSWER {
            return Err(down("it is no HTTP proxy"));
        }
        answer.push(line.read_u8().await.map_err(down)?);
    }
    let first = String::from_utf8_lossy(&answer).lines().next().unwrap_or("").to_string();
    match first.split_whitespace().nth(1).and_then(|code| code.parse::<u16>().ok()) {
        Some(200..300) => Ok(()),
        Some(407) => Err(down("it wants another username and password")),
        Some(code) => Err(down(format!("it answered with status {code}"))),
        None => Err(down("it is no HTTP proxy")),
    }
}

pub async fn through(proxy: &Proxy, to: &Address, trust: &std::rc::Rc<Trust>) -> Result<TcpStream, Failure> {
    if proxy.kind == Kind::Web {
        return relay::open(proxy, trust).await;
    }
    let mut stream = reach(proxy, trust).await?;
    if proxy.kind == Kind::MtProxy {
        return Ok(stream);
    }
    let to = SocketAddr::new(to.0.parse().map_err(down)?, to.1);
    match proxy.kind {
        Kind::Socks4 => socks4(&mut stream, proxy, to).await?,
        Kind::Socks5 => socks5(&mut stream, proxy, to).await?,
        Kind::Http => tunnel(&mut stream, proxy, to).await?,
        _ => {
            let mut safe = trust.secure(&proxy.host, stream).await.map_err(down)?;
            tunnel(&mut safe, proxy, to).await?;
            let (ours, mut theirs) = pair().await.map_err(down)?;
            tokio::task::spawn_local(async move {
                let _ = tokio::io::copy_bidirectional(&mut safe, &mut theirs).await;
            });
            return Ok(ours);
        }
    }
    Ok(stream)
}
