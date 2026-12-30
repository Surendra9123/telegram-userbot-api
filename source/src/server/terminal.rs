// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::pipe::Talk;
use crate::config;
use crate::constants::server::FROM_FILE;
use crate::constants::texts::NO_MORE_INPUT;
use crate::utils::system;
use serde_json::{json, Map, Value};
use std::io::{BufRead, Read, Write};
use std::path::Path;
use tokio::sync::oneshot;

fn problem(answer: &Value) -> String {
    answer["description"].as_str().unwrap_or("The program has ended.").to_string()
}

fn read_line() -> Option<String> {
    let mut line = String::new();
    let size = std::io::stdin().lock().read_line(&mut line).ok()?;
    (size > 0).then(|| line.trim_end_matches(['\r', '\n']).to_string())
}

fn say(question: &str) {
    eprint!("{question}");
    let _ = std::io::stderr().flush();
}

async fn ask(question: &str, hidden: bool) -> Result<String, String> {
    say(question);
    let (tx, rx) = oneshot::channel();
    if hidden {
        system::echo(false);
    }
    std::thread::spawn(move || tx.send(read_line()));
    let line = rx.await.ok().flatten();
    if hidden {
        system::echo(true);
        eprintln!();
    }
    line.map(|line| if hidden { line } else { line.trim().to_string() }).ok_or_else(|| NO_MORE_INPUT.to_string())
}

pub fn ask_for_keys(settings: &str) -> Result<(), String> {
    let known = |name: &str| std::env::var(name).is_ok_and(|v| !v.is_empty());
    if known("API_ID") && known("API_HASH") || Path::new(settings).exists() {
        return Ok(());
    }
    eprintln!("Every program needs its own API_ID and API_HASH from https://my.telegram.org. They are free.");
    let mut all = String::new();
    for name in ["API_ID", "API_HASH"] {
        say(&format!("{name}: "));
        all.push_str(&format!("{name}={}\n", read_line().ok_or(NO_MORE_INPUT)?.trim()));
    }
    let bad = |e: std::io::Error| format!("{settings} cannot be written: {e}.");
    system::new_private_file(settings).and_then(|mut file| file.write_all(all.as_bytes())).map_err(bad)?;
    config::load(settings, true).map(|_| ()).inspect_err(|_| {
        let _ = std::fs::remove_file(settings);
    })
}

pub async fn log_in(talk: &mut Talk, more: &[String]) -> Result<(), String> {
    let test = more.iter().any(|a| a == "test");
    let mut state = Value::Null;
    loop {
        let login = state["login"].as_str().unwrap_or("").to_string();
        let given = match state["state"].as_str() {
            Some("ready") => {
                let user = &state["user"];
                eprintln!("Logged in: {} ({}).", user["first_name"].as_str().unwrap_or(""), user["id"]);
                return Ok(());
            }
            Some("password") => json!({ "login": login, "password": ask("Password: ", true).await? }),
            Some("code") => {
                let how = state["sent_by"].as_str().unwrap_or("Telegram");
                let code = ask(&format!("Code (sent by {how}, empty to have it sent another way): "), false).await?;
                if code.is_empty() { json!({ "login": login, "resend": true }) } else { json!({ "login": login, "code": code }) }
            }
            _ => {
                let text = ask("Phone number with country code, or the token of a bot: ", false).await?;
                json!({ if text.contains(':') { "bot_token" } else { "phone_number" }: text, "test_mode": test })
            }
        };
        let answer = talk.ask(json!({ "method": "login", "params": given })).await;
        if answer["ok"] == true {
            state = answer["result"].clone();
            continue;
        }
        let text = problem(&answer);
        eprintln!("{text}");
        if answer.is_null() {
            return Err(text);
        }
        if text.contains("start again") || text.contains("has expired") {
            state = Value::Null;
        }
    }
}

fn params_of(given: &[String], home: &Path, raw: bool) -> Result<Value, String> {
    let object = |text: &str| match serde_json::from_str(text) {
        Ok(Value::Object(all)) => Ok(Value::Object(all)),
        _ => Err("The parameters must be a JSON object.".to_string()),
    };
    match given {
        [one] if one == "-" => {
            let mut text = String::new();
            std::io::stdin().lock().read_to_string(&mut text).map_err(|e| e.to_string())?;
            return object(&text);
        }
        [one] if one.trim_start().starts_with('{') => return object(one),
        _ => {}
    }
    let mut all = Map::new();
    for one in given {
        let (name, value) = one.split_once('=').ok_or_else(|| format!("{one} is not a parameter. Write name=value."))?;
        let value = match value.strip_prefix(FROM_FILE) {
            Some(path) if !path.starts_with("//") => format!("{FROM_FILE}//{}", home.join(path).display()).into(),
            _ if raw => serde_json::from_str(value).unwrap_or_else(|_| value.into()),
            _ => value.into(),
        };
        all.insert(name.into(), value);
    }
    Ok(all.into())
}

pub async fn call(talk: &mut Talk, mut given: &[String], home: &Path) -> Result<(), String> {
    let mut request = json!({});
    if let [flag, id, rest @ ..] = given {
        if flag == "--account" {
            request["account"] = id.clone().into();
            given = rest;
        }
    }
    let (method, given) = given.split_first().ok_or("Which method?")?;
    request["method"] = method.clone().into();
    request["params"] = params_of(given, home, method.starts_with("raw/"))?;
    let answer = talk.ask(request).await;
    if answer["ok"] != true {
        return Err(problem(&answer));
    }
    println!("{}", answer["result"]);
    Ok(())
}
