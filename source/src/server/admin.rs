// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError, App};
use crate::constants::server::ACCOUNTS_IN_A_LIST;
use crate::methods::params::Params;
use crate::methods;
use crate::utils::{self, system};
use serde_json::{json, Map, Value};
use std::rc::Rc;

pub fn may_enter(app: &App, key: &str) -> bool {
    let wanted = &app.cfg().admin_key;
    !wanted.is_empty() && utils::same_secret(key, wanted)
}

fn state(account: &Account) -> &'static str {
    match (account.meter.blocked.get(), account.is_refused()) {
        (true, _) => "blocked",
        (_, true) => "refused",
        _ => "ready",
    }
}

fn about(app: &App, account: &Account) -> Value {
    let mut out = account.peers.borrow().user(account.id);
    let inbox = account.inbox.borrow();
    let more = json!({
        "state": state(account),
        "pending_update_count": inbox.waiting(),
        "pending_update_bytes": inbox.bytes(),
        "has_webhook": inbox.hook.is_some(),
        "disk_bytes": app.vault.size(account.id),
        "requests": account.meter.count.get(),
        "last_request_date": account.meter.used_at.get(),
        "own_limits": account.meter.own(),
    });
    if let (Some(out), Value::Object(more)) = (out.as_object_mut(), more) {
        out.extend(more);
    }
    out
}

fn account(app: &App, params: &Params) -> Result<Rc<Account>, ApiError> {
    let id = params.int("user_id").ok_or_else(|| ApiError::bad("user_id is empty"))?;
    let found = app.accounts.borrow().values().find(|a| a.id == id).cloned();
    found.ok_or_else(|| ApiError::bad("this account is not on this server."))
}

pub fn stats(app: &App, http: usize) -> Value {
    let accounts = app.accounts.borrow();
    let count = |what: &str| accounts.values().filter(|a| state(a) == what).count();
    let sum = |of: &dyn Fn(&Account) -> u64| accounts.values().map(|a| of(a)).sum::<u64>();
    json!({
        "uptime": (utils::now() - app.began) as u64,
        "accounts": accounts.len(),
        "refused": count("refused"),
        "blocked": count("blocked"),
        "open_logins": app.logins.borrow().values().filter(|l| l.is_open()).count(),
        "http_connections": http,
        "requests": sum(&|a| a.meter.count.get()),
        "pending_update_count": sum(&|a| a.inbox.borrow().waiting() as u64),
        "memory_bytes": system::memory(),
        "disk_bytes": sum(&|a| app.vault.size(a.id)),
        "free_disk_bytes": system::free_disk(),
    })
}

pub async fn run(app: &Rc<App>, method: &str, mut params: Params, http: usize) -> Result<String, ApiError> {
    let answer = match method.to_ascii_lowercase().as_str() {
        "getstats" => stats(app, http),
        "getaccounts" => {
            let mut all: Vec<_> = app.accounts.borrow().values().cloned().collect();
            all.sort_by_key(|a| a.id);
            let (from, most) = (params.int("offset").unwrap_or(0).max(0) as usize, params.int("limit").unwrap_or(100).clamp(1, ACCOUNTS_IN_A_LIST) as usize);
            json!({ "total_count": all.len(), "accounts": all.iter().skip(from).take(most).map(|a| about(app, a)).collect::<Vec<_>>() })
        }
        "getlimits" => account(app, &params)?.show_limits(),
        "setlimits" => {
            let account = account(app, &params)?;
            params.all.remove("user_id");
            let given: Map<String, Value> = std::mem::take(&mut params.all);
            account.set_limits(&given)?;
            crate::notice!("[{}] The administrator changed the limits.", account.id);
            account.show_limits()
        }
        "blockaccount" | "unblockaccount" => {
            let (account, on) = (account(app, &params)?, method.to_ascii_lowercase() == "blockaccount");
            account.block(on);
            crate::notice!("[{}] The account was {} by the administrator.", account.id, if on { "blocked" } else { "unblocked" });
            true.into()
        }
        "checkproxy" => app.check_proxy(&params).await?,
        "removeaccount" => methods::log_out(&account(app, &params)?).await?,
        _ => return Err(ApiError::new(404, "Not Found: the admin methods are getStats, getAccounts, getLimits, setLimits, blockAccount, unblockAccount, checkProxy and removeAccount.")),
    };
    Ok(answer.to_string())
}
