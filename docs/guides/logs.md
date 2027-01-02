---
title: Logs
about: What the program did, and why something does not work.
---

The program writes what it does into `userbot_api.log`. An error in the log says what went wrong, with whose account, and what Telegram answered.

::: python
It is in the folder of the account, for example `my_account/`. With the [imports of Kurigram](guide:pyrogram) it is in `~/.local/share/telegram_userbot_api/`, or in your own `folder` or `workdir`.
:::

::: javascript
It is in the folder of the account, for example `my_account/`.
:::

::: languages
It is in the folder that you name in the command. For the HTTP server that is `data/`, and the log is shown in the terminal too.
:::

## See everything

Write this into the file `.env` in the same folder. It is in use after 2 seconds, without a restart:

```ini
LOG_LEVEL=debug
```

`LOG_LEVEL=debug` can also be an environment variable of your own program. The `.env` comes first.

| Level | What is written |
|---|---|
| `error` | Something is broken: a damaged database, wrong settings, an error inside the program. |
| `warning` | Something does not work at the moment: no connection for 10 seconds, a refused login, a webhook that takes nothing, a slow or full disk. |
| `notice` | Rare and important: start and stop, logins, changed settings, a problem that is over. |
| `info` | Every failed request with its reason, every connection that begins or ends, logins step by step, breaks that Telegram asks for, missed updates, once an hour a summary. |
| `debug` | Everything: each request, each call to Telegram with its duration, each update and why it was or was not handed out, each upload and download with its speed. |

A level includes all levels above it. The usual one is `info`. `debug` needs a little more time for each request and fills the log quickly, so change it back afterwards. `LOG_MAX_MB` and `LOG_BACKUPS` limit the size, see [Settings](guide:settings).

## Read a line

```text
[2026-12-30 02:03:36.355] INFO : [1001] sendMessage(chat_id=@nobody_here, text) failed after 3 ms: 400 Bad Request: chat not found (Telegram said 400 USERNAME_NOT_OCCUPIED).
```

The number in brackets is the account. Other lines begin with `[Login ab3f]` for a login that is not finished, `[HTTP]`, `[Pipe]`, `[Telegram]`, `[Disk]` or `[Program]`.

Of the parameters only the names are written, and the values of ids, `offset`, `limit` and `timeout`. Message texts, names of sent files, phone numbers, codes, passwords, tokens, session strings and the passwords of proxies are never in the log. Ids and usernames of chats and the addresses of clients are, so look through it before you show it to others.

## Find the reason

| Problem | Look for |
|---|---|
| A request fails. | `failed after`. The part behind `Telegram said` is Telegram's own word for it. |
| A request is slow. | `Telegram answered … in … ms` is Telegram's part, `took … ms` is all of it. |
| Telegram slows you down. | `Telegram wants a pause of`. |
| An update does not arrive. | With `debug`: `Telegram sent` shows that it came. After it comes `is update 57` if it was handed out, or the reason why not: `is not among the wanted kinds of updates`, `comes from an own request`, `is dropped`. |
| A handler does not run. | With `debug`: `fits 0 handlers`. |
| The webhook gets nothing. | `The webhook did not take an update`, with the reason. |
| The connection is bad. | `Connection 1 to … ended after` and `failed after` with the reason, `no connection to Telegram for`. |
| A login fails. | The lines with the same `[Login …]`. |
| Everything stops for a moment. | `It stood still for`. The computer was too busy or asleep. |
| The program needs more and more memory. | `Running for` shows the memory once an hour. `Kept in memory`, the line after it, shows how many people, chats, messages and other things are kept. All of them have a limit. |

::: python
## The log of your own program

The package writes to the usual log of Python what it asks the program for, how long that took and which handler is called:

```python
import logging

logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(message)s")
logging.getLogger("telegram_userbot_api").setLevel(logging.DEBUG)
```
:::

::: javascript
## The log of your own program

The package writes to the usual log of Node.js what it asks the program for, how long that took and which handler is called. Your program needs no change:

```bash
NODE_DEBUG=telegram-userbot-api node bot.mjs
```
:::

## Report an error

A line with `an error inside the program, please report it` is a mistake in this project. [Open an issue](https://github.com/Surendra9123/telegram-userbot-api/issues) with that line and those before it.
