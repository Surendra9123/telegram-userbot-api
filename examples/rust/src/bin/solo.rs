// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use serde_json::{json, Value};
use std::collections::VecDeque;
use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Solo {
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    waiting: VecDeque<Value>,
    number: u64,
}

fn setting(name: &str, usual: &str) -> String {
    std::env::var(name).unwrap_or(usual.into())
}

impl Solo {
    fn start(folder: &str) -> Result<Self> {
        let program = Command::new(setting("PROGRAM", "./userbot_api")).args(["pipe", folder]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (input, output) = (program.stdin.ok_or("no input")?, program.stdout.ok_or("no output")?);
        Ok(Solo { input, output: BufReader::new(output), waiting: VecDeque::new(), number: 0 })
    }

    fn read(&mut self) -> Result<Value> {
        let mut line = String::new();
        match self.output.read_line(&mut line)? {
            0 => Err("The program has ended.".into()),
            _ => Ok(serde_json::from_str(&line)?),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        loop {
            self.number += 1;
            writeln!(self.input, "{}", json!({ "id": self.number, "method": method, "params": params }))?;
            let mut line = self.read()?;
            while line["id"] != self.number {
                self.waiting.push_back(line);
                line = self.read()?;
            }
            if line["ok"] == true {
                return Ok(line["result"].take());
            }
            match line["parameters"]["retry_after"].as_u64() {
                Some(wait) => sleep(Duration::from_secs(wait)),
                None => return Err(line["description"].as_str().unwrap_or("no answer").into()),
            }
        }
    }

    fn next(&mut self) -> Result<Value> {
        self.waiting.pop_front().map_or_else(|| self.read(), Ok)
    }
}

fn main() -> Result<()> {
    let mut app = Solo::start(&setting("FOLDER", "my_data"))?;
    let me = app.call("getMe", json!({}))?;
    println!("Logged in as {}", me["first_name"].as_str().unwrap_or(""));

    let file = std::env::temp_dir().join("hello.txt");
    std::fs::write(&file, "Hello from Rust\n")?;
    app.call("sendMessage", json!({ "chat_id": "me", "text": "Hello from <b>Rust</b>, without a server", "parse_mode": "HTML" }))?;
    app.call("sendDocument", json!({ "chat_id": "me", "caption": "A file from Rust", "document": format!("file://{}", file.display()) }))?;

    println!("Write .ping in any chat, Ctrl+C ends the program");
    app.call("receiveUpdates", json!({ "allowed_updates": ["message"] }))?;
    loop {
        let line = app.next()?;
        if line["ok"] == false {
            println!("Problem: {}", line["description"]);
        }
        let message = &line["update"]["message"];
        if message["text"] == ".ping" && message["from"]["id"] == me["id"] {
            let reply = json!({ "message_id": message["message_id"] });
            app.call("sendMessage", json!({ "chat_id": message["chat"]["id"], "text": "pong", "reply_parameters": reply }))?;
        }
    }
}
