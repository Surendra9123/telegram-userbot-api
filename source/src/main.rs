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
mod safe;
mod schema;
mod store;
mod updates;
mod util;
mod web;

use accounts::App;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::signal::unix::{signal, SignalKind};

const SETTINGS: &str = ".env";
const DATABASES: &str = "accounts";
const KEY: &str = "accounts.key";
const LOG: &str = "userbot_api.log";
const LAST_WORDS: f64 = 5.0;
const WRONG_SETTINGS: i32 = 2;
const LOOK_EVERY: f64 = 2.0;
const DISK_EVERY: f64 = 10.0;

fn main() {
    prepare();
    store::small_databases();
    if std::env::args().nth(1).as_deref() == Some("settings") {
        return print!("{}", config::template());
    }
    #[cfg(feature = "fake")]
    if let Some(what) = std::env::args().nth(1) {
        return checks::run(&what);
    }
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let done = match runtime {
        Ok(runtime) => tokio::task::LocalSet::new().block_on(&runtime, run()),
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

async fn watch(app: Rc<App>) {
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
        match config::load(SETTINGS) {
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

async fn run() -> Result<(), String> {
    if !engine::crypt::possible() {
        return Err("this processor has no AES and SHA instructions".into());
    }
    let cfg = config::load(SETTINGS).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(WRONG_SETTINGS);
    });
    log::set(cfg.log_level, cfg.log_bytes, cfg.log_backups, cfg.log_screen);
    log::start(LOG);
    let (listen, port) = (cfg.listen, cfg.port);
    let listener = tokio::net::TcpListener::bind((listen, port)).await.map_err(|e| format!("{listen}, port {port} cannot be used: {e}"))?;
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
    notice!("Userbot API listens on http://{}, {count} accounts, layer {} with {methods} methods and {types} types", std::net::SocketAddr::new(listen, port), app.schema.layer);
    tokio::task::spawn_local(watch(app.clone()));
    let server = Rc::new(http::Server { app: app.clone(), busy: Cell::new(0), open: RefCell::default() });
    let (mut term, mut int) = (signal(SignalKind::terminate()).map_err(|e| e.to_string())?, signal(SignalKind::interrupt()).map_err(|e| e.to_string())?);
    tokio::select! {
        _ = http::serve(server.clone(), listener) => {}
        _ = term.recv() => {}
        _ = int.recv() => {}
    }
    let end = util::now() + LAST_WORDS;
    let hooks: Vec<_> = app.accounts.borrow().values().filter_map(|a| a.inbox.borrow().hook.clone()).collect();
    hooks.iter().for_each(|h| h.paused.set(true));
    while (server.busy.get() > 0 || hooks.iter().any(|h| h.flying.get() > 0)) && util::now() < end {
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
