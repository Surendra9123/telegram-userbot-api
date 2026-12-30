// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::ApiError;
use crate::constants::network::{INNER_NAMES, TRUST_FOR, WEB_ANSWER_LIMIT, WEB_CONNECT_LIMIT, WEB_MOVES, WEB_NAME};
use crate::constants::texts::INSIDE_ADDRESS;
use crate::engine::pause;
use crate::files::source::{Given, Room, Spool};
use crate::utils;
use base64::Engine;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::client::conn::http1::SendRequest;
use hyper::header::{ACCEPT, AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_TYPE, HOST, LOCATION, USER_AGENT};
use hyper::{Request, Response, Uri};
use hyper_util::rt::TokioIo;
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{ring, verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;

trait Wire: AsyncRead + AsyncWrite + Unpin {}
impl<T: AsyncRead + AsyncWrite + Unpin> Wire for T {}

pub type Line = SendRequest<Full<Bytes>>;
pub type Trusted = Arc<ClientConfig>;

#[derive(Default)]
pub struct Trust {
    known: RefCell<Option<(f64, Trusted)>>,
    pub inside: Cell<bool>,
}

#[derive(Clone)]
pub struct Address {
    tls: bool,
    pub host: String,
    pub port: u16,
    path: String,
    named: String,
    login: Option<String>,
}

#[derive(Debug)]
struct Own {
    exact: Vec<CertificateDer<'static>>,
    chain: Option<Arc<WebPkiServerVerifier>>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Own {
    fn verify_server_cert(&self, end: &CertificateDer<'_>, more: &[CertificateDer<'_>], name: &ServerName<'_>, ocsp: &[u8], now: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        if self.exact.iter().any(|c| c == end) {
            return Ok(ServerCertVerified::assertion());
        }
        match &self.chain {
            Some(chain) => chain.verify_server_cert(end, more, name, ocsp, now),
            None => Err(CertificateError::UnknownIssuer.into()),
        }
    }

    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(ring::default_provider())
}

fn settings(provider: &Arc<CryptoProvider>) -> Result<rustls::ConfigBuilder<ClientConfig, rustls::WantsVerifier>, String> {
    ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().map_err(|e| e.to_string())
}

pub fn trust_only(pem: &str) -> Result<Trusted, String> {
    let provider = provider();
    let exact: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(pem.as_bytes()).filter_map(Result::ok).collect();
    let mut roots = RootCertStore::empty();
    if exact.is_empty() || roots.add_parsable_certificates(exact.iter().cloned()).0 == 0 {
        return Err("it holds no certificate in the PEM format".into());
    }
    let chain = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone()).build().ok();
    let own = Own { exact, chain, provider: provider.clone() };
    Ok(Arc::new(settings(&provider)?.dangerous().with_custom_certificate_verifier(Arc::new(own)).with_no_client_auth()))
}

fn is_public(ip: IpAddr) -> bool {
    let four = |ip: Ipv4Addr| {
        let [a, b, c, _] = ip.octets();
        let special = matches!((a, b, c), (0 | 10 | 127, ..) | (100, 64..=127, _) | (169, 254, _) | (172, 16..=31, _) | (192, 168, _) | (192, 0, 0 | 2) | (198, 18 | 19, _) | (198, 51, 100) | (203, 0, 113));
        !special && a < 224
    };
    match ip {
        IpAddr::V4(ip) => four(ip),
        IpAddr::V6(ip) => match (ip.to_ipv4_mapped(), ip.segments()) {
            (Some(inner), _) => four(inner),
            (None, [0x2001, 0 | 0xdb8, ..] | [0x2002, ..]) => false,
            (None, [first, ..]) => first & 0xe000 == 0x2000,
        },
    }
}

pub fn is_outside(url: &str) -> bool {
    let named = |host: &str| {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        host.rsplit_once('.').is_some_and(|(_, last)| last.bytes().any(|b| b.is_ascii_alphabetic()) && !last.starts_with("0x") && !INNER_NAMES.contains(&last))
    };
    let Ok(address) = Address::parse(url) else { return false };
    url.contains("://") && address.login.is_none() && address.host.parse().map_or_else(|_| named(&address.host), is_public)
}

impl Trust {
    pub fn allows(&self, ip: IpAddr) -> bool {
        self.inside.get() || is_public(ip) && UdpSocket::bind((ip, 0)).is_err()
    }

    pub fn everything() -> Self {
        Trust { inside: Cell::new(true), ..Trust::default() }
    }

    pub async fn secure(&self, host: &str, stream: TcpStream) -> Result<TlsStream<TcpStream>, String> {
        self.secure_with(self.usual().await?, host, stream).await
    }

    async fn secure_with(&self, config: Trusted, host: &str, stream: TcpStream) -> Result<TlsStream<TcpStream>, String> {
        let name = ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
        within(WEB_CONNECT_LIMIT * 2.0, "SSL error", TlsConnector::from(config).connect(name, stream)).await
    }

    async fn usual(&self) -> Result<Trusted, String> {
        if let Some((_, known)) = self.known.borrow().as_ref().filter(|(at, _)| utils::now() - at < TRUST_FOR) {
            return Ok(known.clone());
        }
        let load = || {
            let mut roots = RootCertStore::empty();
            let found = rustls_native_certs::load_native_certs();
            if roots.add_parsable_certificates(found.certs).0 == 0 {
                return Err("this server has no list of trusted certificates (package ca-certificates)".to_string());
            }
            Ok(Arc::new(settings(&provider())?.with_root_certificates(roots).with_no_client_auth()))
        };
        let new = tokio::task::spawn_blocking(load).await.map_err(|e| e.to_string())??;
        *self.known.borrow_mut() = Some((utils::now(), new.clone()));
        Ok(new)
    }
}

async fn within<T, E: ToString>(limit: f64, what: &str, work: impl Future<Output = Result<T, E>>) -> Result<T, String> {
    match tokio::time::timeout(Duration::from_secs_f64(limit), work).await {
        Ok(done) => done.map_err(|e| format!("{what}: {}", e.to_string())),
        Err(_) => Err(format!("{what}: timed out")),
    }
}

impl Address {
    pub fn parse(url: &str) -> Result<Self, String> {
        let url = url.trim();
        let mut clean = if url.contains("://") { String::new() } else { "https://".to_string() };
        for b in url.split('#').next().unwrap_or("").bytes() {
            if b.is_ascii_graphic() { clean.push(b as char) } else { clean.push_str(&format!("%{b:02X}")) }
        }
        let uri: Uri = clean.parse().map_err(|e: hyper::http::uri::InvalidUri| e.to_string())?;
        let tls = match uri.scheme_str() {
            Some("http") => false,
            Some("https") => true,
            _ => return Err("it must begin with http:// or https://".into()),
        };
        let named = uri.authority().ok_or("it names no server")?.as_str();
        let (login, named) = named.rsplit_once('@').map_or((None, named), |(login, rest)| (Some(login), rest));
        let host = uri.host().unwrap_or("").trim_matches(['[', ']']).to_string();
        if host.is_empty() {
            return Err("it names no server".into());
        }
        Ok(Address {
            tls,
            host,
            port: uri.port_u16().unwrap_or(if tls { 443 } else { 80 }),
            path: uri.path_and_query().map_or("/", |p| p.as_str()).to_string(),
            named: named.to_string(),
            login: login.map(|l| format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(crate::server::http::unescaped(l)))),
        })
    }

    fn next(&self, place: &str) -> Result<Self, String> {
        let scheme = if self.tls { "https" } else { "http" };
        let folder = self.path.split('?').next().unwrap_or("/").rsplit_once('/').map_or("", |p| p.0);
        Address::parse(&match place {
            whole if whole.contains("://") => whole.to_string(),
            same if same.starts_with("//") => format!("{scheme}:{same}"),
            root if root.starts_with('/') => format!("{scheme}://{}{root}", self.named),
            near => format!("{scheme}://{}{folder}/{near}", self.named),
        })
    }

    pub async fn find(&self, trust: &Trust) -> Result<Vec<IpAddr>, String> {
        let found = within(WEB_CONNECT_LIMIT, "failed to resolve host", tokio::net::lookup_host((self.host.as_str(), self.port))).await?;
        let all: Vec<IpAddr> = found.map(|a| a.ip()).collect();
        if all.is_empty() {
            return Err("failed to resolve host".into());
        }
        let good: Vec<IpAddr> = all.into_iter().filter(|ip| trust.allows(*ip)).collect();
        if good.is_empty() { Err(INSIDE_ADDRESS.into()) } else { Ok(good) }
    }

    pub async fn open(&self, ip: Option<IpAddr>, trust: &Trust, own: Option<Trusted>) -> Result<(Line, IpAddr), String> {
        let ways = match ip {
            Some(ip) if !trust.allows(ip) => return Err(INSIDE_ADDRESS.into()),
            Some(ip) => vec![ip],
            None => self.find(trust).await?,
        };
        let mut last = String::new();
        for ip in ways {
            let stream = match within(WEB_CONNECT_LIMIT, "connection failed", TcpStream::connect(SocketAddr::new(ip, self.port))).await {
                Ok(stream) => stream,
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            let _ = stream.set_nodelay(true);
            let wire: Box<dyn Wire> = if self.tls {
                let config = match own.clone() {
                    Some(own) => own,
                    None => trust.usual().await?,
                };
                Box::new(trust.secure_with(config, &self.host, stream).await?)
            } else {
                Box::new(stream)
            };
            let (line, connection) = hyper::client::conn::http1::handshake(TokioIo::new(wire)).await.map_err(|e| e.to_string())?;
            tokio::task::spawn_local(async move {
                let _ = connection.await;
            });
            return Ok((line, ip));
        }
        Err(last)
    }

    pub fn on(&self, path: &str) -> Self {
        Address { path: path.to_string(), ..self.clone() }
    }

    pub fn request(&self, method: &str) -> hyper::http::request::Builder {
        let out = Request::builder().method(method).uri(&self.path).header(HOST, &self.named);
        match &self.login {
            Some(login) => out.header(AUTHORIZATION, login),
            None => out,
        }
    }
}

fn name_in(response: &Response<Incoming>, address: &Address) -> String {
    let given = response.headers().get(CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()).and_then(|v| v.split("filename=").nth(1));
    let given = given.map(|v| v.split(';').next().unwrap_or("").trim().trim_matches('"').to_string()).filter(|n| !n.is_empty());
    let last = || crate::server::http::unescaped(address.path.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or(""));
    given.unwrap_or_else(last).rsplit('/').next().unwrap_or("").to_string()
}

pub async fn fetch(trust: &Trust, url: &str, room: Room) -> Result<Given, ApiError> {
    let failed = |e: String| ApiError::bad(format!("failed to get HTTP URL content ({e})"));
    let mut address = Address::parse(url).map_err(|e| ApiError::bad(format!("wrong HTTP URL specified ({e})")))?;
    for _ in 0..WEB_MOVES {
        let (mut line, _) = address.open(None, trust, None).await.map_err(failed)?;
        let request = address.request("GET").header(USER_AGENT, WEB_NAME).header(ACCEPT, "*/*").body(Full::default()).map_err(|e| failed(e.to_string()))?;
        let mut response = within(WEB_ANSWER_LIMIT, "no answer", line.send_request(request)).await.map_err(failed)?;
        if response.status().is_redirection() {
            let place = response.headers().get(LOCATION).and_then(|v| v.to_str().ok()).ok_or_else(|| failed(response.status().to_string()))?;
            address = address.next(place).map_err(failed)?;
            continue;
        }
        if response.status() != 200 {
            return Err(failed(response.status().to_string()));
        }
        let mut spool = Spool::new(room);
        let name = name_in(&response, &address);
        let mime = response.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        loop {
            let frame = tokio::select! {
                frame = response.frame() => frame,
                _ = pause(WEB_ANSWER_LIMIT) => return Err(failed("no more data".into())),
            };
            let Some(frame) = frame else { break };
            if let Ok(data) = frame.map_err(|e| failed(e.to_string()))?.into_data() {
                spool.add(&data).await?;
            }
        }
        return Ok(Given { name, mime, data: spool.done().await?, origin: None });
    }
    Err(failed("too many redirects".into()))
}
