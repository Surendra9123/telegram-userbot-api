---
title: Examples
description: Programs in nine languages, a small client, Bot API libraries and webhooks
nav_order: 13
---

# Examples

All programs are in the folder [examples](https://github.com/Surendra9123/telegram-userbot-api/tree/main/examples). Its [README](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/README.md) says how to start each of them and what it needs.

## With the packages

[easy.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/easy.py) and [easy.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/easy.mjs) are the easiest start. [handlers.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/handlers.py) and [handlers.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/handlers.mjs) show [handlers](handlers.md) for reactions, deleted messages and new logins, questions, and actions without a function.

[buttons.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/buttons.py) and [buttons.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/buttons.mjs) are [bots](bots.md) with buttons, inline mode and payment in Telegram Stars. [pyrogram_bot.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/pyrogram_bot.py) is a bot [written for Pyrogram](pyrogram.md), only its import is another one.

## Without a server

Each of these starts the [program itself](pipe.md), sends a text and a file to Saved Messages, then waits for messages and answers your own `.ping` with "pong":

* [Bash](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/bash/solo.sh)
* [C#](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/csharp/solo.cs)
* [Go](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/go/solo.go)
* [Java](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/java/Solo.java)
* [JavaScript](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/solo.mjs)
* [PHP](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/php/solo.php)
* [Python](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/solo.py)
* [Ruby](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/ruby/solo.rb)
* [Rust](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/rust/src/bin/solo.rs)

A single request from the shell:

```bash
./userbot_api call my_data sendMessage chat_id=me text=Hello
```

All others below work with the [server](start.md).

## Send a message

Python:

```python
import os

import requests

url = f"http://127.0.0.1:8090/user{os.environ['TOKEN']}/sendMessage"
answer = requests.post(url, json={"chat_id": "me", "text": "Hello"}).json()
print(answer["result"]["message_id"])
```

JavaScript:

```js
const response = await fetch(`http://127.0.0.1:8090/user${process.env.TOKEN}/sendMessage`, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ chat_id: "me", text: "Hello" }),
});
const answer = await response.json();
console.log(answer.result.message_id);
```

Bash:

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/sendMessage" -d chat_id=me -d text=Hello
```

## Answer messages

Each of these does the same through the server:

* [Python](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/bot.py)
* [JavaScript](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/bot.mjs)
* [PHP](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/php/bot.php)
* [Ruby](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/ruby/bot.rb)
* [Go](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/go/bot.go)
* [Java](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/java/Bot.java)
* [C#](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/csharp/bot.cs)
* [Rust](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/rust/src/main.rs)
* [Bash](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/bash/bot.sh)

## A small client

[userbot.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/userbot.py) and [userbot.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/userbot.mjs) are small clients to copy into your own project. They work much like Pyrogram or Kurigram:

```python
from userbot import Userbot

app = Userbot()
app.send_message(chat_id="me", text="Hello")
app.resolve_peer(chat_id="@telegram")
app.invoke("messages.getHistory", peer="@telegram", limit=3)

for message in app.history("@telegram", limit=200):
    print(message.get("text"))

@app.on_message(lambda message: message.get("text") == "hi")
def greet(message):
    app.send_message(chat_id=message["chat"]["id"], text="Hello!")

app.run()
```

Every method of this API is there: `getChatHistory` is `app.get_chat_history(…)` in Python and `app.getChatHistory({…})` in JavaScript. `invoke` calls any method of Telegram itself.

[advanced.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/advanced.py) and [advanced.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/advanced.mjs) use them for commands you write in any chat, such as `.translate en`, `.remind 20m drink water` or `.id @name`.

[raw.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/raw.py) calls [methods of Telegram itself](raw.md).

## Bot API libraries

[aiogram_bot.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/aiogram_bot.py) and [grammy_bot.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/grammy_bot.mjs), explained under [Requests](requests.md#libraries-made-for-bots).

## Webhooks

[webhook.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/webhook.py) and [webhook.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/webhook.mjs) receive the messages instead of asking for them. See [Webhook](updates.md#webhook).

## Good to know

* Everything that came in since the last program is handed to the program you start, and then it is gone from the queue. The messages stay in Telegram.
* Only one program per account can collect messages at a time.
* Your own messages have `"outgoing": true`, except in Saved Messages. That is why the examples compare `from.id` with the account's own number.
