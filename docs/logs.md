---
title: Logs
description: Where the log is, what its lines mean, and how to find out why something does not work
nav_order: 9.2
---

# Logs

The program writes what it does into `userbot_api.log`. An error in the log says what went wrong, with whose account, and what Telegram answered.

| You use | The log is in |
|---|---|
| the HTTP server | `data/`, and in the terminal |
| `Client` for Python or JavaScript | the folder of the account, for example `my_account/` |
| [the imports of Kurigram](pyrogram.md) | `~/.local/share/telegram_userbot_api/`, or your own `folder` or `workdir` |
| [the program without a server](pipe.md) | the folder that you name in the command |

## See everything

Write this into the `.env` in the same folder. It is in use after 2 seconds, without a restart:

```bash
LOG_LEVEL=debug
```

Without a server, `LOG_LEVEL=debug` can also be an environment variable of your own program. The `.env` comes first.

| Level | What is written |
|---|---|
| `error` | Something is broken: a damaged database, wrong settings, an error inside the program. |
| `warning` | Something does not work at the moment: no connection for 10 seconds, a refused login, a webhook that takes nothing, a slow or full disk. |
| `notice` | Rare and important: start and stop, logins, changed settings, a problem that is over. |
| `info` | Every failed request with its reason, every connection that begins or ends, logins step by step, waits that Telegram asks for, missed updates, once an hour a summary. |
| `debug` | Everything: each request, each call to Telegram with its duration, each update and why it was or was not handed out, each upload and download with its speed. |

A level includes all levels above it. The usual one is `info`, with `PUBLIC=yes` it is `notice`. `debug` needs a little more time for each request and fills the log quickly, so change it back afterwards. `LOG_MAX_MB` and `LOG_BACKUPS` limit the size, see [Settings](settings.md).

## Read a line

```
[2026-12-30 02:03:36.355] INFO : [1001] sendMessage(chat_id=@nobody_here, text) failed after 3 ms: 400 Bad Request: chat not found (Telegram said 400 USERNAME_NOT_OCCUPIED).
```

The number in brackets is the account. Other lines begin with `[Login ab3f]` for a login that is not finished, `[HTTP]`, `[Pipe]`, `[Telegram]`, `[Disk]` or `[Program]`.

Of the parameters only the names are written, and the values of ids, `offset`, `limit` and `timeout`. Message texts, names of sent files, phone numbers, codes, passwords, tokens, session strings and the passwords of proxies are never in the log. Ids and usernames of chats and the addresses of clients are, so look through it before you show it to others.

## Find the reason

| Problem | Look for |
|---|---|
| a request fails | `failed after`. The part behind `Telegram said` is Telegram's own word for it |
| a request is slow | `Telegram answered … in … ms` is Telegram's part, `took … ms` is all of it |
| Telegram slows you down | `Telegram wants a pause of` |
| an update does not arrive | with `debug`: `Telegram sent` shows that it came. After it comes `is update 57` if it was handed out, or the reason why not: `is not among the wanted kinds of updates`, `comes from an own request`, `is dropped` |
| a handler does not run | with `debug`: `fits 0 handlers`, and the log of your own program, see below |
| the webhook gets nothing | `The webhook did not take an update` with the reason |
| the connection is bad | `Connection 1 to … ended after` and `failed after` with the reason, `no connection to Telegram for` |
| a login fails | the lines with the same `[Login …]` |
| everything stops for a moment | `It stood still for`: the computer was too busy or asleep |

## The log of your own program

The packages write to the usual log of each language what they ask the program for, how long that took and which handler is called.

Python:

```python
import logging

logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s: %(message)s")
logging.getLogger("telegram_userbot_api").setLevel(logging.DEBUG)
```

JavaScript, without a change in the program:

```bash
NODE_DEBUG=telegram-userbot-api node bot.js
```

## Report an error

A line with `an error inside the program, please report it` is a mistake in this project. [Open an issue](https://github.com/Surendra9123/telegram-userbot-api/issues) with that line and those before it.
