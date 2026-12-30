---
title: Requests
description: Address, parameters, answers and errors
nav_order: 4
---

# Requests

```text
http://127.0.0.1:8090/user<token>/<method>
```

GET or POST; parameters as query, form, multipart or JSON. The answers look like those of the Bot API:

```json
{"ok":true,"result":…}
{"ok":false,"error_code":429,"description":"Too Many Requests: retry after 17","parameters":{"retry_after":17}}
```

What `result` is depends on the method: [Types](types.md) explains every field. A method that answers `true` answers `false` when Telegram took the request but says that nothing was done. Without HTTP the same requests go [directly to the program](pipe.md). All methods are under [Methods](methods.md), programs in nine languages under [Examples](examples.md).

## Parameters

| Sent as | How |
|---|---|
| query | `curl 'http://127.0.0.1:8090/user<token>/getChat?chat_id=me'` |
| form | `curl …/sendMessage -d chat_id=me -d text=Hello` |
| JSON | `curl …/sendMessage -H 'Content-Type: application/json' -d '{"chat_id":"me","text":"Hello"}'` |
| multipart, for [files](files.md) | `curl …/sendPhoto -F chat_id=me -F photo=@cat.jpg` |

`chat_id` is a number, a `@username`, a `t.me/…` link or `me` for Saved Messages.

## Errors

| `error_code` | When |
|---|---|
| 400 | Something in the request is wrong, `description` says what. |
| 401 | The token is wrong, or Telegram refuses the login: [log in](login.md) again. |
| 403 | The account may not do this in this chat, or the administrator of the server blocked it. |
| 404 | The method does not exist. |
| 409 | `getUpdates` while a webhook is set, or two programs collect updates at the same time. |
| 413 | The file is bigger than this server allows. |
| 429 | Too many requests: wait as many seconds as `parameters.retry_after` says, then repeat. |
| 500 | Telegram or this server had a problem, `description` says which. With `"parameters":{"outcome_unknown":true}` the connection broke off and nobody can say whether the request was carried out: look before you repeat it. |
| 503, 504 | Telegram cannot be reached at the moment, or a bot did not answer in time. |
| 507 | The disk of the server is full. |

## Libraries made for bots

`/bot<token>/<method>` works like `/user<token>/<method>`, so such a library only needs another server address and the account's token. Tested with aiogram and grammY.

```python
from aiogram import Bot
from aiogram.client.session.aiohttp import AiohttpSession
from aiogram.client.telegram import TelegramAPIServer

server = TelegramAPIServer.from_base("http://127.0.0.1:8090")
bot = Bot(TOKEN, session=AiohttpSession(api=server))
```

```js
import { Bot } from "grammy";

const bot = new Bot(TOKEN, { client: { apiRoot: "http://127.0.0.1:8090" } });
```
