// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

mod accounts;
mod admin;
#[cfg(feature = "fake")]
mod checks;
mod config;
mod engine;
mod files;
mod http;
mod limits;
mod log;
mod methods;
mod pack;
mod pipe;
mod safe;
mod schema;
mod store;
mod updates;
mod util;
mod web;

use accounts::App;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs::{DirBuilder, File, TryLockError};
use std::io::IsTerminal;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::rc::Rc;
use tokio::signal::unix::{signal, SignalKind};

const SETTINGS: &str = ".env";
const DATABASES: &str = "accounts";
const KEY: &str = "accounts.key";
const LOG: &str = "userbot_api.log";
const LAST_WORDS: f64 = 5.0;
const LOCK_WAIT: f64 = 5.0;
const WRONG_SETTINGS: i32 = 2;
const LOOK_EVERY: f64 = 2.0;
const DISK_EVERY: f64 = 10.0;

fn main() {
    prepare();
    store::small_databases();
    let (what, folder) = (std::env::args().nth(1), std::env::args().nth(2));
    let home = match (what.as_deref(), folder) {
        (Some("settings"), _) => return print!("{}", config::template()),
        (Some("pipe"), Some(folder)) => Some(enter(&folder).unwrap_or_else(|e| {
            eprintln!("{folder} cannot be used: {e}");
            std::process::exit(WRONG_SETTINGS);
        })),
        #[cfg(feature = "fake")]
        (Some(what), _) if what != "pipe" => return checks::run(what),
        (Some(_), _) => {
            eprintln!("usage: userbot_api [pipe <folder> | settings]");
            std::process::exit(WRONG_SETTINGS);
        }
        _ => None,
    };
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let done = match runtime {
        Ok(runtime) => tokio::task::LocalSet::new().block_on(&runtime, run(home)),
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = done {
        error!("{e}");
        eprintln!("{e}");
        log::finish();
        std::process::exit(1);
    }
    log::finish();
}

fn prepare() {
    const ARENAS: i32 = -8;
    const TRIM_AFTER: i32 = -1;
    const OWN_PLACE_FROM: i32 = -3;
    unsafe {
        libc::umask(0o077);
        libc::mallopt(ARENAS, 2);
        libc::mallopt(TRIM_AFTER, 256 << 10);
        libc::mallopt(OWN_PLACE_FROM, 128 << 10);
        let mut files = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut files) == 0 {
            files.rlim_cur = files.rlim_max;
            libc::setrlimit(libc::RLIMIT_NOFILE, &files);
        }
    }
}

fn enter(folder: &str) -> std::io::Result<PathBuf> {
    let home = std::env::current_dir()?;
    DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
    std::env::set_current_dir(folder)?;
    Ok(home)
}

async fn lock() -> Result<File, String> {
    let bad = |e: std::io::Error| format!("the folder cannot be locked: {e}");
    let folder = File::open(".").map_err(bad)?;
    let end = util::now() + LOCK_WAIT;
    loop {
        match folder.try_lock() {
            Ok(()) => return Ok(folder),
            Err(TryLockError::Error(e)) => return Err(bad(e)),
            Err(TryLockError::WouldBlock) if util::now() > end => {
                return Err(format!("another Userbot API uses {}", std::env::current_dir().unwrap_or_default().display()));
            }
            Err(TryLockError::WouldBlock) => engine::pause(0.05).await,
        }
    }
}

fn look_at_disk(app: &App) {
    let (least, free) = (app.cfg().min_free_disk, util::free_disk());
    let full = free < least;
    if app.disk_is_full.replace(full) != full {
        if full {
            warning!("[Disk] only {} MB are free, no more updates and big uploads are stored until {} MB are free", free >> 20, least >> 20);
        } else {
            notice!("[Disk] there is enough room again");
        }
    }
}

async fn watch(app: Rc<App>, piped: bool) {
    let time = || std::fs::metadata(SETTINGS).and_then(|m| m.modified()).ok();
    let (mut seen, mut disk_at) = (time(), util::now());
    loop {
        engine::pause(LOOK_EVERY).await;
        app.accounts.borrow().values().for_each(|a| a.look_at_dates());
        if util::now() - disk_at > DISK_EVERY {
            disk_at = util::now();
            look_at_disk(&app);
        }
        let now = time();
        if now.is_none() || now == seen {
            continue;
        }
        seen = now;
        match config::load(SETTINGS, piped) {
            Ok(mut cfg) => {
                let same = cfg.fixed_as(&app.cfg());
                if cfg != *app.cfg() {
                    app.use_settings(cfg);
                    notice!("The changed settings are in use now");
                }
                if !same {
                    warning!("API_ID, API_HASH, LISTEN and PORT only change after a restart");
                }
                look_at_disk(&app);
            }
            Err(e) => error!("The changed settings are not used: {e}"),
        }
    }
}

async fn run(home: Option<PathBuf>) -> Result<(), String> {
    if !engine::crypt::possible() {
        return Err("this processor has no AES and SHA instructions".into());
    }
    let cfg = config::load(SETTINGS, home.is_some()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(WRONG_SETTINGS);
    });
    let _lock = lock().await?;
    log::set(cfg.log_level, cfg.log_bytes, cfg.log_backups, cfg.log_screen);
    log::start(LOG);
    let (listen, port) = (cfg.listen, cfg.port);
    let listener = match home {
        None => Some(tokio::net::TcpListener::bind((listen, port)).await.map_err(|e| format!("{listen}, port {port} cannot be used: {e}"))?),
        Some(_) => None,
    };
    let schema = schema::Schema::load()?;
    let hello = Rc::new(engine::pool::hello(schema.layer, cfg.api_id));
    let (methods, types) = schema.size();
    let (stored, stored_too) = tokio::sync::mpsc::unbounded_channel();
    let (vault, saved) = store::Vault::open(DATABASES, KEY, stored).unwrap_or_else(|e| {
        error!("{e}");
        eprintln!("{e}");
        log::finish();
        std::process::exit(WRONG_SETTINGS);
    });
    let app = Rc::new(App {
        settings: RefCell::new(Rc::new(cfg.clone())),
        schema,
        vault,
        hello,
        accounts: RefCell::new(HashMap::new()),
        logins: RefCell::new(HashMap::new()),
        trust: web::Trust::default(),
        login_rate: RefCell::default(),
        disk_is_full: Cell::new(false),
        began: util::now(),
    });
    app.use_settings(cfg);
    look_at_disk(&app);
    tokio::task::spawn_local(updates::watch_store(app.clone(), stored_too));
    let count = saved.len();
    for (store, account) in saved {
        let id = account.id;
        if app.add_account(account, store).is_none() {
            error!("[{id}] the saved login is damaged, log in again");
        }
    }
    let place = listener.as_ref().map_or("answers without a server".into(), |_| format!("listens on http://{}", std::net::SocketAddr::new(listen, port)));
    notice!("Userbot API {place}, {count} accounts, layer {} with {methods} methods and {types} types", app.schema.layer);
    tokio::task::spawn_local(watch(app.clone(), home.is_some()));
    let server = Rc::new(http::Server { app: app.clone(), busy: Cell::new(0), open: RefCell::default() });
    let (mut term, mut int) = (signal(SignalKind::terminate()).map_err(|e| e.to_string())?, signal(SignalKind::interrupt()).map_err(|e| e.to_string())?);
    let pipe = home.map(|home| pipe::Pipe::new(server.clone(), home));
    let by_hand = pipe.is_none() || std::io::stdin().is_terminal();
    let work = async {
        match (&pipe, listener) {
            (Some(pipe), _) => pipe.serve().await,
            (None, Some(listener)) => http::serve(server.clone(), listener).await,
            _ => {}
        }
    };
    tokio::select! {
        _ = work => {}
        _ = term.recv() => {}
        _ = async { while int.recv().await.is_some() && !by_hand {} } => {}
    }
    let end = util::now() + LAST_WORDS;
    let hooks: Vec<_> = app.accounts.borrow().values().filter_map(|a| a.inbox.borrow().hook.clone()).collect();
    hooks.iter().for_each(|h| h.paused.set(true));
    if let Some(pipe) = &pipe {
        let _ = tokio::time::timeout(std::time::Duration::from_secs_f64(LAST_WORDS), pipe.idle()).await;
    }
    let ahead = || app.accounts.borrow().values().any(|a| a.inbox.borrow().is_ahead());
    while (server.busy.get() > 0 || hooks.iter().any(|h| h.flying.get() > 0) || ahead()) && util::now() < end {
        engine::pause(0.02).await;
    }
    let accounts: Vec<_> = app.accounts.borrow().values().cloned().collect();
    for account in &accounts {
        updates::save(account);
        account.note_all_dates();
        account.close();
    }
    for account in &accounts {
        account.store.close().await;
    }
    notice!("Userbot API stopped");
    Ok(())
}
