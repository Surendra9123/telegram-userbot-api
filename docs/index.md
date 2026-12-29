---
title: Home
description: Programs for Telegram user accounts, with Python, JavaScript or any language
nav_order: 1
---

# Telegram Userbot API

Programs for Telegram **user accounts**, in a few lines and very fast.
{: .fs-6 .fw-300 }

[Python](python.md){: .btn .btn-primary .mr-2 }
[JavaScript](javascript.md){: .btn .btn-primary .mr-2 }
[Any language](pipe.md){: .btn .btn-primary .mr-2 }
[Server](start.md){: .btn .btn-primary .mr-2 }
[Source code](https://github.com/Surendra9123/telegram-userbot-api){: .btn }

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

The [Python](python.md) and [JavaScript](javascript.md) packages bring the finished program along, for Linux, Windows and macOS. Nothing has to be compiled.

Every other language uses the [program itself](pipe.md), one file and no server. From the shell:

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
./userbot_api login my_data
./userbot_api call my_data sendMessage chat_id=me text=Hello
```

If several programs or computers share the accounts, it can also be an HTTP [server](start.md) that works like the Bot API:

```bash
curl http://127.0.0.1:8090/user<token>/sendMessage -d chat_id=me -d text=Hello
```

```json
{"ok":true,"result":{"message_id":42,"from":{…},"chat":{…},"date":1798416000,"text":"Hello"}}
```

It runs on your own computer and speaks Telegram's protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers) by Lonami.

* **Fast and small**: one program written in Rust that needs only a few megabytes. [Compared with Python libraries](https://surendra9123.github.io/telegram-userbot-api/speed/)
* **Any language**: there are [ready programs](examples.md) in nine languages
* **Bot API libraries**: aiogram and grammY work after changing the [server address](requests.md#libraries-made-for-bots)
* **Bots too**: they [log in with their token](bots.md) and need no Bot API server
* **Programs for Pyrogram and Kurigram**: they [run here with another import](pyrogram.md), and all bots share one small program
* **No server needed**: a program [starts it and talks to it directly](pipe.md), the way TDLib is used
* **More than bots can do**: read [chats and their history](user-methods.md), search, join, press the buttons of bots, schedule messages, stories, folders, privacy
* **What is new in Telegram**: [rich messages](rich.md), [gifts, Telegram Stars and the wallet](money.md), newsfeed, business accounts
* **All of Telegram**: [every method](raw.md) of the Telegram API can be called directly, with an example for each
* **Everything explained**: [what every method answers](types.md), field by field, with examples
* **Files**: up to 2 GB, with Telegram Premium [4 GB](files.md)
* **Handlers in Rust**: [say what to react to](handlers.md), and filters and simple actions run without a line of Python or JavaScript
* **Behind a firewall**: SOCKS, HTTP, MTProto and web [proxies](proxies.md), several at once, the quickest one that works is used
* **Nothing gets lost**: [updates](updates.md) survive a crash, and gaps are fetched after an outage
* **Many accounts**: every account has its own encrypted database and its own [limits](settings.md)

{: .warning }
Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots. See [Limits](behaviour.md#limits).
