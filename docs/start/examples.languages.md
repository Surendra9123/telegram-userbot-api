---
title: Examples
about: Complete programs in nine languages, with and without a server.
for: languages
---

All programs are in the folder [examples](repo:examples/). Its [README](repo:examples/README.md) says how to start each of them, and every one is tested with each new version.

## In your language

Each of these starts the program itself, sends a text and a file to Saved Messages, and answers your own `.ping` with "pong". The second one does the same through the [server](guide:server).

| Language | Without a server | With the server |
|---|---|---|
| Bash | [solo.sh](repo:examples/bash/solo.sh) | [bot.sh](repo:examples/bash/bot.sh) |
| C# | [solo.cs](repo:examples/csharp/solo.cs) | [bot.cs](repo:examples/csharp/bot.cs) |
| Go | [solo.go](repo:examples/go/solo.go) | [bot.go](repo:examples/go/bot.go) |
| Java | [Solo.java](repo:examples/java/Solo.java) | [Bot.java](repo:examples/java/Bot.java) |
| JavaScript | [solo.mjs](repo:examples/javascript/solo.mjs) | [bot.mjs](repo:examples/javascript/bot.mjs) |
| PHP | [solo.php](repo:examples/php/solo.php) | [bot.php](repo:examples/php/bot.php) |
| Python | [solo.py](repo:examples/python/solo.py) | [bot.py](repo:examples/python/bot.py) |
| Ruby | [solo.rb](repo:examples/ruby/solo.rb) | [bot.rb](repo:examples/ruby/bot.rb) |
| Rust | [solo.rs](repo:examples/rust/src/bin/solo.rs) | [main.rs](repo:examples/rust/src/main.rs) |

## For the server

| Program | What it shows |
|---|---|
| [userbot.py](repo:examples/python/userbot.py), [userbot.mjs](repo:examples/javascript/userbot.mjs) | Small clients to copy into your own project. |
| [advanced.py](repo:examples/python/advanced.py), [advanced.mjs](repo:examples/javascript/advanced.mjs) | Commands you write in any chat, such as `.translate en` or `.remind 20m drink water`. |
| [raw.py](repo:examples/python/raw.py) | Calls [methods of Telegram itself](raw:). |
| [aiogram_bot.py](repo:examples/python/aiogram_bot.py), [grammy_bot.mjs](repo:examples/javascript/grammy_bot.mjs) | [Libraries made for bots](guide:libraries). |
| [webhook.py](repo:examples/python/webhook.py), [webhook.mjs](repo:examples/javascript/webhook.mjs) | Receive messages with a [webhook](guide:webhooks). |
