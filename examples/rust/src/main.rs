// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use reqwest::blocking::multipart::{Form, Part};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::error::Error;
use std::thread::sleep;
use std::time::Duration;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Api {
    client: Client,
    base: String,
}

impl Api {
    fn new() -> Result<Self> {
        let server = std::env::var("API").unwrap_or("http://127.0.0.1:8090".into());
        let client = Client::builder().timeout(Duration::from_secs(90)).build()?;
        Ok(Api { client, base: format!("{server}/user{}", std::env::var("TOKEN")?) })
    }

    fn send(&self, method: &str, fill: impl Fn(RequestBuilder) -> RequestBuilder) -> Result<Value> {
        loop {
            let request = self.client.post(format!("{}/{method}", self.base));
            let mut answer: Value = fill(request).send().and_then(|a| a.json()).map_err(|e| e.without_url())?;
            if answer["ok"] == true {
                return Ok(answer["result"].take());
            }
            match answer["parameters"]["retry_after"].as_u64() {
                Some(wait) => sleep(Duration::from_secs(wait)),
                None => return Err(answer["description"].as_str().unwrap_or("no answer").into()),
            }
        }
    }

    fn call(&self, method: &str, params: Value) -> Result<Value> {
        self.send(method, |request| request.json(&params))
    }

    fn on_message(&self, message: &Value, me: &Value) -> Result<()> {
        if message["text"] == ".ping" && message["from"]["id"] == me["id"] {
            let reply = json!({ "message_id": message["message_id"] });
            self.call("sendMessage", json!({ "chat_id": message["chat"]["id"], "text": "pong", "reply_parameters": reply }))?;
        }
        Ok(())
    }

    fn updates(&self, offset: &mut i64, me: &Value) -> Result<()> {
        let updates = self.call("getUpdates", json!({ "offset": *offset, "timeout": 50 }))?;
        for update in updates.as_array().into_iter().flatten() {
            *offset = update["update_id"].as_i64().unwrap_or(0) + 1;
            if update["message"].is_object() {
                self.on_message(&update["message"], me)?;
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let api = Api::new()?;
    let me = api.call("getMe", json!({}))?;
    println!("Logged in as {}", me["first_name"].as_str().unwrap_or(""));

    api.call("sendMessage", json!({ "chat_id": "me", "text": "Hello from <b>Rust</b>", "parse_mode": "HTML" }))?;
    api.send("sendDocument", |request| {
        let file = Part::bytes(b"Hello from Rust\n".to_vec()).file_name("hello.txt");
        request.multipart(Form::new().text("chat_id", "me").text("caption", "A file from Rust").part("document", file))
    })?;

    println!("Write .ping in any chat, Ctrl+C ends the program");
    let mut offset = 0;
    loop {
        if let Err(error) = api.updates(&mut offset, &me) {
            println!("Problem: {error}");
            sleep(Duration::from_secs(2));
        }
    }
}
