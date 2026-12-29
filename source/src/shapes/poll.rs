// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{chat_id_of, Peers};
use crate::text::from_telegram;
use serde_json::{Map, Value};

pub fn words(out: &mut Map<String, Value>, name: &str, entities: &str, from: &Value, peers: &Peers) {
    out.insert(name.into(), from["text"].clone());
    if from["entities"].as_array().is_some_and(|l| !l.is_empty()) {
        out.insert(entities.into(), from_telegram(&from["entities"], peers));
    }
}

pub fn poll(media: &Value, peers: &Peers) -> Value {
    let (poll, results) = (&media["poll"], &media["results"]);
    let yes = |name: &str| poll[name] == true;
    let mut out = Map::new();
    out.insert("id".into(), poll["id"].to_string().into());
    words(&mut out, "question", "question_entities", &poll["question"], peers);
    let votes = |option: &Value| results["results"].as_array().and_then(|all| all.iter().find(|r| r["option"] == *option));
    let (mut options, mut chosen, mut correct) = (Vec::new(), Vec::new(), Vec::new());
    for (i, answer) in poll["answers"].as_array().into_iter().flatten().enumerate() {
        let mut option = Map::new();
        option.insert("persistent_id".into(), answer["option"].clone());
        words(&mut option, "text", "text_entities", &answer["text"], peers);
        let found = votes(&answer["option"]);
        option.insert("voter_count".into(), found.and_then(|r| r["voters"].as_i64()).unwrap_or(0).into());
        if found.is_some_and(|r| r["chosen"] == true) {
            chosen.push(i);
        }
        if found.is_some_and(|r| r["correct"] == true) {
            correct.push(i);
        }
        options.push(Value::Object(option));
    }
    let mut put = |name: &str, value: Value| {
        if !value.is_null() {
            out.insert(name.into(), value);
        }
    };
    put("options", options.into());
    put("total_voter_count", results["total_voters"].as_i64().unwrap_or(0).into());
    put("is_closed", yes("closed").into());
    put("is_anonymous", (!yes("public_voters")).into());
    put("type", if yes("quiz") { "quiz" } else { "regular" }.into());
    put("allows_multiple_answers", yes("multiple_choice").into());
    put("allows_revoting", (!yes("revoting_disabled")).into());
    put("members_only", yes("subscribers_only").into());
    put("country_codes", poll["countries_iso2"].clone());
    if !correct.is_empty() {
        put("correct_option_ids", correct.into());
    }
    if !chosen.is_empty() {
        put("chosen_option_ids", chosen.into());
    }
    if results["solution"].as_str().is_some_and(|s| !s.is_empty()) {
        put("explanation", results["solution"].clone());
        put("explanation_entities", from_telegram(&results["solution_entities"], peers));
    }
    put("open_period", poll["close_period"].clone());
    put("close_date", poll["close_date"].clone());
    Value::Object(out)
}

pub fn task(item: &Value, peers: &Peers) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("id".into(), item["id"].clone());
    words(&mut out, "text", "text_entities", &item["title"], peers);
    out
}

pub fn checklist(media: &Value, peers: &Peers) -> Value {
    let list = &media["todo"];
    let done = |id: &Value| media["completions"].as_array().and_then(|all| all.iter().find(|c| c["id"] == *id));
    let tasks = list["list"].as_array().into_iter().flatten().map(|item| {
        let mut out = task(item, peers);
        if let Some(done) = done(&item["id"]) {
            match chat_id_of(&done["completed_by"]) {
                Some(id) if id > 0 => out.insert("completed_by_user".into(), peers.user(id)),
                Some(id) => out.insert("completed_by_chat".into(), peers.chat(id)),
                None => None,
            };
            out.insert("completion_date".into(), done["date"].clone());
        }
        Value::Object(out)
    });
    let tasks: Vec<Value> = tasks.collect();
    let mut out = Map::new();
    words(&mut out, "title", "title_entities", &list["title"], peers);
    out.insert("tasks".into(), tasks.into());
    for (name, there) in [("others_can_add_tasks", "others_can_append"), ("others_can_mark_tasks_as_done", "others_can_complete")] {
        if list[there] == true {
            out.insert(name.into(), true.into());
        }
    }
    Value::Object(out)
}
