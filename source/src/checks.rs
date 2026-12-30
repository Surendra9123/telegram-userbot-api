// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::password::prove;
use crate::accounts::peers::Peers;
use crate::schema::decode::base64_of;
use crate::schema::encode::{from_base64, Book, Side, Trouble};
use crate::schema::{Def, Kind, Schema};
use crate::shapes::message::convert;
use crate::shapes::recent::Recent;
use crate::storage::pack::{pack, unpack};
use crate::text::{self, html, markdown};
use crate::updates::rules::Handlers;
use crate::utils;
use serde_json::{json, Map, Value};
use std::io::{Read, Write};

const LARGEST_REQUEST: usize = 32 << 10;

fn dice(n: u64) -> u64 {
    u64::from_le_bytes(utils::random()) % n
}

fn blob(most: u64) -> Vec<u8> {
    let size = if dice(20) == 0 { 250 + dice(20) } else { dice(most) };
    (0..size).map(|_| dice(256) as u8).collect()
}

fn make(schema: &Schema, types: &[std::rc::Rc<Def>], kind: &Kind, depth: usize) -> Value {
    match kind {
        Kind::Flags => Value::Null,
        Kind::True => true.into(),
        Kind::Bool => (dice(2) == 0).into(),
        Kind::Int => (i64::from_le_bytes(utils::random()) as i32).into(),
        Kind::Long => i64::from_le_bytes(utils::random()).into(),
        Kind::Double => (dice(1 << 40) as f64 / 1024.0 - 1e6).into(),
        Kind::Text => blob(12).iter().map(|b| if b % 9 == 0 { '🏟' } else { (b'a' + b % 26) as char }).collect::<String>().into(),
        Kind::Bytes => base64_of(&blob(12)).into(),
        Kind::Wide(n) => base64_of(&(0..*n).map(|_| dice(256) as u8).collect::<Vec<u8>>()).into(),
        Kind::List(inner) => (0..if depth > 3 { 0 } else { dice(3) }).map(|_| make(schema, types, inner, depth + 1)).collect(),
        Kind::Query => json!({ "_": "help.getConfig" }),
        Kind::Object(ty) => {
            let mut all: Vec<_> = types.iter().filter(|d| matches!(&d.gives, Kind::Object(t) if t == ty)).collect();
            all.sort_by_key(|d| (d.fields.iter().filter(|f| f.flag.is_none() && matches!(f.kind, Kind::Object(_))).count(), d.fields.len()));
            let pick = if depth > 3 { 0 } else { dice(all.len() as u64) as usize };
            fill(schema, types, all[pick], depth + 1)
        }
    }
}

fn fill(schema: &Schema, types: &[std::rc::Rc<Def>], def: &Def, depth: usize) -> Value {
    let mut out = Map::new();
    out.insert("_".into(), (&*def.name).into());
    for field in def.fields.iter().filter(|f| f.kind != Kind::Flags) {
        if field.flag.is_some() && (depth > 3 || dice(2) == 0) {
            continue;
        }
        out.insert(field.name.clone(), make(schema, types, &field.kind, depth));
    }
    let same_flag: Vec<_> = def.fields.iter().filter(|f| f.flag.is_some() && f.kind != Kind::True && out.contains_key(&f.name)).map(|f| f.flag).collect();
    for field in def.fields.iter().filter(|f| same_flag.contains(&f.flag) && f.flag.is_some()) {
        if !out.contains_key(&field.name) {
            out.insert(field.name.clone(), make(schema, types, &field.kind, depth.max(3)));
        }
    }
    let flags_of_true: Vec<_> = def.fields.iter().filter(|f| f.kind == Kind::True && out.contains_key(&f.name)).map(|f| f.flag).collect();
    for field in def.fields.iter().filter(|f| f.flag.is_some() && flags_of_true.contains(&f.flag)) {
        if !out.contains_key(&field.name) {
            out.insert(field.name.clone(), make(schema, types, &field.kind, depth.max(3)));
        }
    }
    Value::Object(out)
}

fn convert_check(times: usize) {
    let schema = Schema::load().expect("schema");
    let (types, _) = schema.all();
    let mut recent = Recent::default();
    let mut done = 0;
    for _ in 0..times {
        for def in types.iter().filter(|d| matches!(&d.gives, Kind::Object(t) if &**t == "Message")) {
            let message = fill(&schema, &types, def, 0);
            done += convert(&message, &Peers::default(), &mut recent).is_some() as usize;
        }
    }
    println!("{done} random messages converted");
}

fn schema_check(times: usize) {
    let schema = Schema::load().expect("schema");
    let (types, methods) = schema.all();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut wrong = 0;
    for (def, method) in types.iter().map(|d| (d, false)).chain(methods.iter().map(|d| (d, true))) {
        for _ in 0..times {
            let value = fill(&schema, &types, def, 0);
            let data = schema.write_any(def, &value, &Peers::default()).unwrap_or_else(|e| panic!("{} {e:?} {value}", def.name));
            if !method && !value.to_string().contains("help.getConfig") {
                let back = schema.read_object(&data);
                if back.as_ref() != Ok(&value) {
                    wrong += 1;
                    eprintln!("{}: {value} became {back:?}", def.name);
                }
            }
            for cut in [0, 4, data.len() / 2 / 4 * 4, data.len().saturating_sub(4)] {
                let _ = schema.read_object(&data[..cut]);
            }
            let mut spoiled = data.clone();
            let place = dice(data.len() as u64) as usize;
            spoiled[place] ^= 1 << dice(8);
            let _ = schema.read_object(&spoiled);
            let _ = writeln!(out, "{}", json!([method, value, base64_of(&data)]));
        }
    }
    eprintln!("{} types and {} methods, {wrong} wrong", types.len(), methods.len());
}

struct Everybody;

impl Book for Everybody {
    fn find(&self, who: &Value, side: Side) -> Result<Value, Trouble> {
        match (who.as_str(), side) {
            (Some("me"), Side::Peer) => Ok(json!({ "_": "inputPeerSelf" })),
            (Some("me"), Side::User) => Ok(json!({ "_": "inputUserSelf" })),
            (Some(name), Side::Channel) if name.starts_with('@') => Ok(json!({ "_": "inputChannel", "channel_id": 1, "access_hash": 1 })),
            (Some(name), Side::Peer) if name.starts_with('@') => Ok(json!({ "_": "inputPeerUser", "user_id": 1, "access_hash": 1 })),
            (Some(name), Side::User) if name.starts_with('@') => Ok(json!({ "_": "inputUser", "user_id": 1, "access_hash": 1 })),
            _ => Err(Trouble::Wrong(format!("{who} is no {side:?}"))),
        }
    }
}

fn examples_check(given: &Value) {
    let schema = Schema::load().expect("schema");
    let all: Vec<(String, Map<String, Value>, Vec<String>)> = serde_json::from_value(given.clone()).expect("examples");
    assert_eq!(all.len(), schema.size().0, "every method needs an example");
    for (method, params, needed) in &all {
        let write = |params: &Map<String, Value>| schema.write_method(method, &Value::Object(params.clone()), &Everybody);
        write(params).unwrap_or_else(|e| panic!("the example of {method} is wrong: {e:?}"));
        for field in needed {
            let mut fewer = params.clone();
            fewer.remove(field);
            assert!(write(&fewer).is_err(), "{method} does not need {field}");
        }
    }
    println!("the examples of {} raw methods are right", all.len());
}

fn rules_check(given: &Value) {
    let number = |name: &str| given[name].as_i64().unwrap_or(1);
    let memory_now = || utils::system::memory().unwrap_or(0);
    let before = memory_now();
    let read = || Handlers::read(&given["handlers"], 0.0, Box::new(|_| {})).unwrap_or_else(|e| panic!("{}", e.text));
    let began = utils::now();
    let every: Vec<Handlers> = (0..number("accounts")).map(|_| read()).collect();
    let (ready, memory) = (utils::now() - began, memory_now());
    let sort = |update: &Value| every[0].sort(number("me"), update[0].as_str().unwrap_or(""), &update[1]);
    let updates = given["updates"].as_array().map_or(&[][..], Vec::as_slice);
    let found = updates.iter().map(|one| { let found = sort(one); json!([found.told, found.act.iter().map(|h| h.id).collect::<Vec<_>>()]) }).collect::<Value>();
    let began = utils::now();
    for _ in 0..number("rounds") {
        updates.iter().for_each(|one| { std::hint::black_box(sort(one)); });
    }
    let each = (utils::now() - began) / (number("rounds") as f64 * updates.len().max(1) as f64);
    println!("{}", json!({ "found": found, "microseconds": each * 1e6, "read_seconds": ready, "megabytes": memory.saturating_sub(before) as f64 / 1048576.0 }));
}

pub fn small<T>(work: &T) {
    let size = std::mem::size_of_val(work);
    assert!(size <= LARGEST_REQUEST, "a request takes {size} bytes of memory before it begins");
}

pub fn run(what: &str) {
    let given = || {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).expect("input");
        serde_json::from_str::<Value>(&text).expect("json")
    };
    match what {
        "schema" => schema_check(std::env::args().nth(2).and_then(|n| n.parse().ok()).unwrap_or(3)),
        "convert" => convert_check(5000),
        #[cfg(target_arch = "x86_64")]
        "crypt" => {
            assert!(crate::engine::crypto::both_ways_agree());
            println!("both ways to encrypt give the same");
        }
        "proxy" => {
            use crate::engine::network::proxy::{link, read, Entry};
            let show = |entries: Result<Vec<Entry>, String>| match entries.ok().and_then(|e| e.into_iter().next()).flatten() {
                Some(p) => json!([
                    format!("{:?}", p.kind).to_lowercase(),
                    p.host,
                    p.port,
                    p.login.as_ref().map(|l| json!([l.0, l.1])),
                    p.secret.as_ref().map(|s| s.key.iter().map(|b| format!("{b:02x}")).collect::<String>()),
                    p.secret.as_ref().is_some_and(|s| s.padded),
                    p.domain,
                    p.path
                ]),
                None => Value::Null,
            };
            let one = |case: &Value| {
                let found = read(case);
                let again = found.as_ref().map(|all| all.iter().map(link).collect::<Vec<_>>().join(" ")).unwrap_or_default();
                json!([show(found), show(read(&again.into()))])
            };
            println!("{}", given().as_array().expect("a list").iter().map(one).collect::<Value>());
        }
        "examples" => examples_check(&given()),
        "rules" => rules_check(&given()),
        "text" => {
            let one = |case: &Value| {
                let words = case[1].as_str().unwrap_or("");
                let parsed = match case[0].as_str().unwrap_or("") {
                    "html" => html::html(words),
                    "markdown" => markdown::markdown(words),
                    "trim" => Ok(text::trim((words.to_string(), text::given(&case[2])))),
                    _ => markdown::markdown_v2(words),
                };
                match parsed {
                    Ok((words, spans)) => json!([words, spans.iter().map(|s| json!([s.kind, s.at, s.size, s.arg])).collect::<Vec<_>>()]),
                    Err(e) => json!(e),
                }
            };
            println!("{}", given().as_array().map_or(Value::Null, |l| l.iter().map(one).collect()));
        }
        "password" => {
            let about = given();
            let ours = about["ours"].as_str().and_then(from_base64).and_then(|b| b.try_into().ok()).expect("ours");
            let answer = prove(about["password"].as_str().unwrap_or(""), &about["algo"], &about["srp_B"], ours);
            println!("{}", answer.map_or_else(|e| json!({ "error": e }), |p| json!({ "A": base64_of(&p.ours), "M1": base64_of(&p.check) })));
        }
        "log" => {
            let number = |place: usize| std::env::args().nth(place).and_then(|n| n.parse::<u64>().ok()).unwrap_or(1);
            crate::utils::log::set(crate::utils::log::NOTICE, number(2) << 20, number(3) as u32, true);
            crate::utils::log::start("userbot_api.log");
            (0..number(4)).for_each(|n| crate::notice!("{} line {n}", "some words ".repeat(5)));
            crate::utils::log::finish();
        }
        "panic" => {
            crate::utils::log::set(crate::utils::log::NOTICE, 1 << 20, 1, true);
            crate::utils::log::start("userbot_api.log");
            crate::info!("too low");
            crate::notice!("one\ntwo {} three", given().as_str().unwrap_or(""));
            let _ = std::thread::spawn(|| panic!("something is\nbroken")).join();
            crate::utils::log::finish();
        }
        "pack" => {
            let old: Vec<(String, String)> = serde_json::from_value(given()).expect("pairs");
            let mut sizes = (0, 0);
            for (case, packed) in &old {
                assert_eq!(unpack(from_base64(packed).expect("base64")).as_deref(), Some(&**case), "stored updates can no longer be read, pack.words must stay as it is");
            }
            for case in old.into_iter().map(|o| o.0).chain(["", "{", "\u{1}x"].map(String::from)) {
                let packed = pack(&case);
                sizes = (sizes.0 + case.len(), sizes.1 + packed.len());
                if !case.starts_with('\u{1}') {
                    assert_eq!(unpack(packed.clone()).as_deref(), Some(&*case));
                    assert_eq!(unpack(case.clone().into_bytes()), Some(case));
                }
                for _ in 0..200 {
                    let mut spoiled = packed.clone();
                    if let Some(byte) = spoiled.get_mut(dice(packed.len().max(1) as u64) as usize) {
                        *byte ^= 1 << dice(8);
                    }
                    spoiled.truncate(dice(packed.len() as u64 * 2 + 1) as usize);
                    let _ = unpack(spoiled);
                }
            }
            println!("{} bytes of updates packed to {}", sizes.0, sizes.1);
        }
        "packed" => println!("{}", given().as_array().into_iter().flatten().map(|u| json!([u.to_string(), base64_of(&pack(&u.to_string()))])).collect::<Value>()),
        other => panic!("unknown check {other}"),
    }
}

tokio::task_local! {
    static READ: std::cell::RefCell<std::collections::HashSet<String>>;
}

pub fn read(name: &str) {
    let _ = READ.try_with(|all| all.borrow_mut().insert(name.to_string()));
}

pub async fn unread<T>(method: &str, given: Vec<String>, work: impl std::future::Future<Output = Result<T, crate::accounts::ApiError>>) -> Result<T, crate::accounts::ApiError> {
    let Some(file) = std::env::var_os("UNREAD") else { return work.await };
    let (out, names) = READ
        .scope(Default::default(), async {
            let out = work.await;
            let names: Vec<String> = READ.with(|all| given.into_iter().filter(|n| !all.borrow().contains(n)).collect());
            (out, names)
        })
        .await;
    let state = out.as_ref().map_or_else(|e| e.text.clone(), |_| "ok".into());
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = file.write_all(format!("{method}\t{}\t{state}\n", names.join(" ")).as_bytes());
    }
    out
}
