---
title: Coming from Pyrogram
description: A bot or userbot written for Pyrogram or Kurigram runs here with another import
nav_order: 1.15
---

# Coming from Pyrogram

A program written for Pyrogram or [Kurigram](https://github.com/kurigram-org/kurigram) can stay as it is. The Python package has the same `Client`, `filters`, `enums`, `types`, `errors` and `raw` under another name:

```python
from telegram_userbot_api.compat import Client, filters, enums
from telegram_userbot_api.compat.types import InlineKeyboardMarkup, InlineKeyboardButton
from telegram_userbot_api.compat.errors import FloodWait, MessageNotModified
from telegram_userbot_api.compat.raw import functions, types as raw_types

app = Client("my_bot", api_id=12345, api_hash="0123456789abcdef0123456789abcdef", bot_token="123456:AbC…")

@app.on_message(filters.command("start") & filters.private)
async def start(client, message):
    await message.reply_text("**Hello**", reply_markup=InlineKeyboardMarkup([[InlineKeyboardButton("Press", callback_data="yes")]]))

@app.on_callback_query(filters.regex(r"^(yes|no)$"))
async def pressed(client, query):
    await query.answer(query.matches[0].group(1), show_alert=True)

app.run()
```

Or change nothing in the program at all, and put two lines in front of its first import:

```python
from telegram_userbot_api.compat import as_pyrogram
as_pyrogram()

from pyrogram import Client, filters
```

Names, parameters, defaults and behaviour are those of Kurigram 2.2.28: handler groups, `StopPropagation`, plugins, the Markdown with `**`, `__`, `--`, `~~` and `||`, `message.text.markdown`, bound methods such as `message.reply_text`, and the classes of all errors. `FloodWait` is raised, not waited for, unless you set `sleep_threshold`.

## One program for all bots

Connections, encryption, updates and storage are the work of one small program in the background. The first client starts it, all other clients on the computer use the same one, also those of other Python programs. A minute after the last client it ends.

Every bot has an encrypted database of its own. They are in `~/.local/share/telegram_userbot_api`, or where `USERBOT_API_FOLDER` or `Client(folder=…)` says. The [settings](settings.md) in the `.env` there count for all of them.

This is what makes many bots cheap. The same small bot with buttons and three handlers, on the same computer, against a fake Telegram:

| | One bot | Ten bots, each its own Python program | Ten bots in one Python program |
|---|---|---|---|
| Kurigram 2.2.28 | 80 MB | 781 MB | |
| Here, with the shared program | 27 MB | 193 MB | 38 MB |

Memory that several programs share is counted once. What your own program and its other libraries need comes on top in both cases. For ten bots in one program create ten clients and start them with `compose([…])`.

If that program ever dies, the clients start it again and go on where they were. To run it as a service of its own, so that it does not depend on the first client:

```bash
telegram-userbot-api share ~/.local/share/telegram_userbot_api keep
```

## What is different

* **Log in again.** A bot does that by itself with its token. For a user account give `session_string` once, or phone number and code. Old `.session` files are not read. The old program must no longer run.
* **`file_id`.** Those saved by Pyrogram do not work here. Send the file once more and save the new one.
* `export_session_string()` is not possible, the login stays in the encrypted database.
* `client.storage`, `client.session` and `client.media_sessions` are there, but have nothing to do. If you had code that repairs a connection, `await app.reconnect()` replaces it, and it is not needed.
* `proxy`, `transport` and `protocol_factory` work, with [more kinds of proxies](proxies.md).
* `init_connection_params`, `connection_factory`, `storage_engine` and the sizes of caches are accepted and ignored.
