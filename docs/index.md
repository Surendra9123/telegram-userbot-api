---
title: Telegram Userbot API
about: Programs for Telegram user accounts and bots, with Python, JavaScript or any other language.
for: front
---

<p class="lead">Programs for Telegram user accounts and bots, in a few lines and very fast.</p>

## Choose your language

Each language has its own documentation, with the same methods and with examples only in that language.

```made start
```

## A complete program

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

It answers your own `.ping` in any chat with "pong". The first start asks for your phone number and the code from Telegram.

## What it can do

* **Everything an account can do.** Read chats and their history, search, join, react, post stories, schedule messages, press the buttons of bots. There are over 500 [methods](page:methods), each explained with an example.
* **Bots too.** They [log in with their token](guide:bots) and need no Bot API server.
* **Fast and small.** The work is done by one program written in Rust. [Filters and simple actions](guide:handlers) run there, so what you do not want never reaches your own program. [Compared with Python libraries](guide:speed)
* **What is new in Telegram.** [Rich messages](guide:rich), [gifts, Telegram Stars and the wallet](guide:money), newsfeed, business accounts.
* **All of Telegram.** Every [method of Telegram itself](raw:) can be called directly.
* **Programs for Pyrogram and Kurigram.** They [run here with another import](guide:pyrogram).
* **Nothing gets lost.** Updates survive a crash, and [gaps are fetched](guide:behaviour) after an outage.
* **Through every firewall.** SOCKS, HTTP, MTProto and web [proxies](guide:proxies), several at once.
* **Many accounts.** Each has its own encrypted database and its own [limits](guide:settings).

It speaks Telegram's protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers) by Lonami. The [source code](repo:) is under the MIT License.

::: warning
Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots. See [Limits](guide:limits).
:::
