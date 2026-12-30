---
title: Bot API libraries
about: Use aiogram, grammY and other libraries made for bots with a user account.
for: languages
---

`/bot<token>/<method>` works like `/user<token>/<method>`, so such a library only needs another server address and the account's token. Tested with aiogram and grammY.

## aiogram

```python
from aiogram import Bot
from aiogram.client.session.aiohttp import AiohttpSession
from aiogram.client.telegram import TelegramAPIServer

server = TelegramAPIServer.from_base("http://127.0.0.1:8090")
bot = Bot(TOKEN, session=AiohttpSession(api=server))
```

## grammY

```js
import { Bot } from "grammy";

const bot = new Bot(TOKEN, { client: { apiRoot: "http://127.0.0.1:8090" } });
```

[aiogram_bot.py](repo:examples/python/aiogram_bot.py) and [grammy_bot.mjs](repo:examples/javascript/grammy_bot.mjs) are complete programs. For what bots cannot do, call the [methods](page:methods) with the library's own function for unknown methods, or over [HTTP](guide:http).
