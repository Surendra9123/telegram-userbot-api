// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

mod accounts;
#[cfg(feature = "fake")]
mod checks;
mod config;
mod constants;
mod engine;
mod files;
mod methods;
mod schema;
mod server;
mod shapes;
mod storage;
mod text;
mod updates;
mod utils;

use accounts::App;
use crate::constants::server::{ACCOUNTS_FOLDER, CLOCK_LOOK_EVERY, DISK_EVERY, DISK_TELL_EVERY, KEY_FILE, LAST_WORDS_FOR, LOCK_WAIT, LOG_FILE, MEMORY_EVERY, MEMORY_WORTH, SETTINGS_FILE, STOOD_STILL, WRONG_SETTINGS};
use engine::network::Network;
use server::pipe::Talk;
use server::{admin, http, pipe, terminal};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs::{File, TryLockError};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use utils::{log, system, web};

const USAGE: &str = "usage: userbot_api                                          the HTTP server, with the settings in .env
       userbot_api login <folder> [test]                       log in, by questions in the terminal
       userbot_api call <folder> <method> [name=value ...]     call one method and print the answer
       userbot_api pipe <folder>                               for programs: lines of JSON in and out
       userbot_api share <folder> [keep]                       the same for several programs at once, over a socket
       userbot_api settings                                    show every setting";

fn main() {
    system::prepare();
    log::catch_panics();
    storage::small_databases();
    let mut given = std::env::args().skip(1);
    let (what, folder, more) = (given.next(), given.next(), given.collect::<Vec<_>>());
    let how = match what.as_deref() {
        None => How::Server,
        Some("pipe") => How::Pipe,
        Some("share") => How::Share(more.iter().any(|a| a == "keep")),
        Some("login") => How::LogIn(more),
        Some("call") if !more.is_empty() => How::Call(more),
        Some("settings") => return print!("{}", config::template()),
        #[cfg(feature = "fake")]
        Some(what) => return checks::run(what),
        #[cfg(not(feature = "fake"))]
        Some(_) => usage(),
    };
    let home = match (&how, folder) {
        (How::Server, _) => None,
        (_, None) => usage(),
        (_, Some(folder)) => Some(enter(&folder).unwrap_or_else(|e| {
            eprintln!("{folder} cannot be used: {e}.");
            std::process::exit(WRONG_SETTINGS);
        })),
    };
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let done = match runtime {
        Ok(runtime) => tokio::task::LocalSet::new().block_on(&runtime, async { tokio::task::spawn_local(run(how, home)).await.unwrap_or_else(|e| Err(e.to_string())) }),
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

enum How {
    Server,
    Pipe,
    Share(bool),
    LogIn(Vec<String>),
    Call(Vec<String>),
}

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(WRONG_SETTINGS);
}

async fn by_terminal(how: &How, talk: &mut Talk, home: &Path) -> Result<(), String> {
    match how {
        How::Call(given) => terminal::call(talk, given, home).await,
        How::LogIn(more) => terminal::log_in(talk, more).await,
        _ => Ok(()),
    }
}

fn enter(folder: &str) -> std::io::Result<PathBuf> {
    let home = std::env::current_dir()?;
    system::private_folder(folder)?;
    std::env::set_current_dir(folder)?;
    Ok(home)
}

async fn lock() -> Result<File, String> {
    let bad = |e: std::io::Error| format!("The folder cannot be locked: {e}.");
    let folder = system::folder_to_lock().map_err(bad)?;
    let end = utils::now() + LOCK_WAIT;
    loop {
        match folder.try_lock() {
            Ok(()) => return Ok(folder),
            Err(TryLockError::Error(e)) => return Err(bad(e)),
            Err(TryLockError::WouldBlock) if utils::now() > end => {
                return Err(format!("The folder {} is already used by another Userbot API.", std::env::current_dir().unwrap_or_default().display()));
            }
            Err(TryLockError::WouldBlock) => engine::pause(0.05).await,
        }
    }
}

fn look_at_disk(app: &App) {
    let (least, free) = (app.cfg().min_free_disk, system::free_disk());
    let full = free < least;
    if app.disk_is_full.replace(full) != full {
        if full {
            warning!("[Disk] Only {} MB are free. No more updates and big uploads are stored until {} MB are free.", free >> 20, least >> 20);
        } else {
            notice!("[Disk] There is enough room again.");
        }
    }
}

fn tell(app: &App) {
    let about = admin::stats(app, 0);
    let mb = |name: &str| about[name].as_u64().unwrap_or(0) >> 20;
    info!(
        "[Program] Running for {}: {} accounts ({} refused, {} blocked), {} requests, {} waiting updates, {} MB of memory, {} MB of accounts, {} MB of free disk.",
        utils::duration(utils::now() - app.began),
        about["accounts"],
        about["refused"],
        about["blocked"],
        about["requests"],
        about["pending_update_count"],
        mb("memory_bytes"),
        mb("disk_bytes"),
        mb("free_disk_bytes")
    );
    let mut kept: Vec<(&str, usize)> = Vec::new();
    for (name, count) in app.accounts.borrow().values().flat_map(|a| a.counts()).filter(|(_, count)| *count > 0) {
        match kept.iter_mut().find(|(known, _)| *known == name) {
            Some((_, all)) => *all += count,
            None => kept.push((name, count)),
        }
    }
    if !kept.is_empty() {
        let shown: Vec<String> = kept.iter().map(|(name, count)| format!("{count} {name}")).collect();
        info!("[Program] Kept in memory: {}.", shown.join(", "));
    }
}

fn look_at_memory(least: &mut u64) {
    let Some(before) = system::memory().filter(|now| *now > *least + MEMORY_WORTH.max(*least / 10)) else { return };
    system::give_memory_back();
    *least = system::memory().unwrap_or(before);
    debug!("[Program] Gave {} KB of unused memory back; {} MB are in use.", before.saturating_sub(*least) >> 10, *least >> 20);
}

fn look_at_time(slept: f64, clock: &mut i128) {
    if slept > CLOCK_LOOK_EVERY + STOOD_STILL {
        warning!("[Program] It stood still for {:.1} s because the computer was too busy or asleep.", slept - CLOCK_LOOK_EVERY);
    }
    let before = std::mem::replace(clock, utils::wall_offset_ns());
    let moved = (*clock - before) as f64 / 1e9;
    if moved.abs() > STOOD_STILL {
        notice!("[Program] The clock of this computer was moved by {moved:.1} s.");
    }
}

async fn watch(app: Rc<App>, piped: bool) {
    let time = || std::fs::metadata(SETTINGS_FILE).and_then(|m| m.modified()).ok();
    let (mut seen, mut disk_at, mut told_at, mut clock) = (time(), utils::now(), utils::now(), utils::wall_offset_ns());
    let (mut memory_at, mut least) = (utils::now(), 0);
    loop {
        let began = utils::now();
        engine::pause(CLOCK_LOOK_EVERY).await;
        look_at_time(utils::now() - began, &mut clock);
        if utils::now() - told_at > DISK_TELL_EVERY {
            told_at = utils::now();
            tell(&app);
        }
        app.accounts.borrow().values().for_each(|a| a.look_at_dates());
        if utils::now() - memory_at > MEMORY_EVERY {
            memory_at = utils::now();
            look_at_memory(&mut least);
        }
        if utils::now() - disk_at > DISK_EVERY {
            disk_at = utils::now();
            look_at_disk(&app);
        }
        let now = time();
        if now.is_none() || now == seen {
            continue;
        }
        seen = now;
        match config::load(SETTINGS_FILE, piped) {
            Ok(mut cfg) => {
                let same = cfg.fixed_as(&app.cfg());
                if cfg != *app.cfg() {
                    let changes = cfg.changes(&app.cfg().given);
                    app.use_settings(cfg);
                    notice!("The changed settings are in use now: {changes}");
                }
                if !same {
                    warning!("API_ID, API_HASH, LISTEN and PORT only change after a restart.");
                }
                look_at_disk(&app);
            }
            Err(e) => error!("The changed settings are not used: {e}"),
        }
    }
}

async fn run(how: How, home: Option<PathBuf>) -> Result<(), String> {
    let place = home.clone().unwrap_or_default();
    if matches!(how, How::LogIn(_) | How::Call(_)) {
        if let Some(mut talk) = Talk::reach().await {
            return by_terminal(&how, &mut talk, &place).await;
        }
        if matches!(how, How::LogIn(_)) {
            terminal::ask_for_keys(SETTINGS_FILE)?;
        }
    }
    let cfg = config::load(SETTINGS_FILE, home.is_some()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(WRONG_SETTINGS);
    });
    let _lock = lock().await?;
    log::set(cfg.log_level, cfg.log_bytes, cfg.log_backups, cfg.log_screen);
    log::start(LOG_FILE);
    let given = cfg.changes(&Default::default());
    let given = if given.is_empty() { "all as usual" } else { &given };
    info!("Userbot API {} starts on {} with process id {}. Settings: {given}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::process::id());
    if let Some(odd) = &cfg.odd_level {
        warning!("The environment has LOG_LEVEL={}, which is not used. It must be {}.", log::short(odd), config::LEVEL_NAMES);
    }
    let (listen, port) = (cfg.listen, cfg.port);
    let listener = match home {
        None => Some(tokio::net::TcpListener::bind((listen, port)).await.map_err(|e| format!("{listen}, port {port}, cannot be used: {e}."))?),
        Some(_) => None,
    };
    let schema = schema::Schema::load()?;
    let (methods, types) = schema.size();
    let (stored, stored_too) = tokio::sync::mpsc::unbounded_channel();
    let (vault, saved) = storage::Vault::open(ACCOUNTS_FOLDER, KEY_FILE, stored).unwrap_or_else(|e| {
        error!("{e}");
        eprintln!("{e}");
        log::finish();
        std::process::exit(WRONG_SETTINGS);
    });
    let owner_trust = Rc::new(web::Trust::everything());
    let app = Rc::new(App {
        settings: RefCell::new(Rc::new(cfg.clone())),
        schema,
        vault,
        hellos: RefCell::default(),
        accounts: RefCell::new(HashMap::new()),
        logins: RefCell::new(HashMap::new()),
        trust: Rc::default(),
        net: RefCell::new(Network::new(cfg.entries.clone(), cfg.shape, owner_trust.clone())),
        owner_trust,
        login_rate: RefCell::default(),
        disk_is_full: Cell::new(false),
        began: utils::now(),
    });
    app.use_settings(cfg);
    look_at_disk(&app);
    tokio::task::spawn_local(updates::watch_store(app.clone(), stored_too));
    let count = saved.len();
    for (store, account) in saved {
        let id = account.id;
        if app.add_account(account, store).is_none() {
            error!("[{id}] The saved login is damaged. Log in again.");
        }
    }
    let door = listener.as_ref().map_or("answers without a server".into(), |_| format!("listens on http://{}", std::net::SocketAddr::new(listen, port)));
    notice!("Userbot API {door} and has {count} accounts, layer {}, {methods} methods and {types} types.", app.schema.layer);
    tokio::task::spawn_local(watch(app.clone(), home.is_some()));
    let server = Rc::new(http::Server { app: app.clone(), busy: Cell::new(0), open: RefCell::default(), refused: Cell::new((0, f64::NEG_INFINITY)) });
    let (pipe, mut talk) = match how {
        How::Pipe => (Some(pipe::Pipe::new(server.clone(), place.clone())), None),
        How::LogIn(_) | How::Call(_) => {
            let (pipe, talk) = Talk::inside(server.clone(), place.clone());
            (Some(pipe), Some(talk))
        }
        _ => (None, None),
    };
    let by_hand = matches!(how, How::Server) || std::io::stdin().is_terminal();
    let work = async {
        match (&how, listener, talk.as_mut()) {
            (How::Share(keep), ..) => pipe::share(server.clone(), place.clone(), *keep).await,
            (How::Pipe, ..) => {
                if let Some(pipe) = &pipe {
                    pipe.serve().await;
                }
                Ok(())
            }
            (_, Some(listener), _) => {
                http::serve(server.clone(), listener).await;
                Ok(())
            }
            (_, _, Some(talk)) => by_terminal(&how, talk, &place).await,
            _ => Ok(()),
        }
    };
    let done = tokio::select! {
        done = work => {
            info!("[Program] The work is done. Stopping.");
            done
        }
        signal = system::told_to_stop(by_hand) => {
            info!("[Program] Stopping because of {signal}. {} requests are still running.", server.busy.get());
            Ok(())
        }
    };
    if matches!(how, How::LogIn(_)) {
        system::echo(true);
    }
    let end = utils::now() + LAST_WORDS_FOR;
    let hooks: Vec<_> = app.accounts.borrow().values().filter_map(|a| a.inbox.borrow().hook.clone()).collect();
    hooks.iter().for_each(|h| h.paused.set(true));
    if let Some(pipe) = &pipe {
        let _ = tokio::time::timeout(std::time::Duration::from_secs_f64(LAST_WORDS_FOR), pipe.idle()).await;
    }
    app.accounts.borrow().values().for_each(updates::finish);
    let ahead = || app.accounts.borrow().values().any(|a| a.inbox.borrow().is_ahead() || a.inbox.borrow().acting > 0);
    while (server.busy.get() > 0 || hooks.iter().any(|h| h.flying.get() > 0) || ahead()) && utils::now() < end {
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
    notice!("Userbot API stopped after {}.", utils::duration(utils::now() - app.began));
    done
}
