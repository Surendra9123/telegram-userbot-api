---
title: Several accounts
about: Many users and bots in one program.
for: packages
---

Create a client for each account, each with its own name:

::: python
```python
from telegram_userbot_api import Client, compose, filters

first = Client("first")
second = Client("second")

@first.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

second.on_message(filters.chat("@news")).forward("me")

compose([first, second])
```

`compose` starts them all and runs until Ctrl+C.
:::

::: javascript
```js
import { Client, filters } from "telegram-userbot-api";

const first = new Client("first");
const second = new Client("second");

first.onMessage(filters.me, filters.command("ping")).reply("pong");
second.onMessage(filters.chat("@news")).forward("me");

await Promise.all([first.run(), second.run()]);
```
:::

Every account has a folder and an encrypted database of its own. Damage to one does not touch the others.

::: python
For many bots there is a way that needs even less memory: with the [layer for Pyrogram programs](guide:pyrogram#one-program-for-all-bots), all bots on a computer share one program.
:::
