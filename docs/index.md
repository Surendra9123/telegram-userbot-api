---
title: Home
description: An HTTP server like the Telegram Bot API, but for user accounts
nav_order: 1
---

# Telegram Userbot API

An HTTP server that lets programs use Telegram **user accounts** the way the Bot API lets them use bots.
{: .fs-6 .fw-300 }

[Start](start.md){: .btn .btn-primary .mr-2 }
[Source code](https://github.com/Surendra9123/telegram-userbot-api){: .btn }

```bash
curl http://127.0.0.1:8090/user<token>/sendMessage -d chat_id=me -d text=Hello
```

```json
{"ok":true,"result":{"message_id":42,"from":{…},"chat":{…},"date":1798416000,"text":"Hello"}}
```

It runs on your own server and speaks Telegram's protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers) by Lonami.

* **Fast and small**: one program without Python, a server needs only a few megabytes. [Compared with Python libraries](https://surendra9123.github.io/telegram-userbot-api/speed/)
* **Any language**: Everything that can send an HTTP request can use it. There are [ready programs](examples.md) in nine languages
* **Bot API libraries**: aiogram and grammY work after changing the [server address](requests.md#libraries-made-for-bots)
* **No server needed**: a program can also [start it and talk to it directly](pipe.md), the way TDLib is used
* **More than bots can do**: read [chats and their history](user-methods.md), search, join, press the buttons of bots, schedule messages
* **All of Telegram**: [every method](raw.md) of the Telegram API can be called directly, with an example for each
* **Files**: up to 2 GB, with Telegram Premium [4 GB](files.md)
* **Nothing gets lost**: [updates](updates.md) are stored before they are handed out, gaps are fetched after an outage
* **Many accounts**: every account has its own encrypted database and its own [limits](settings.md)

{: .warning }
Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots. See [Limits](behaviour.md#limits).
