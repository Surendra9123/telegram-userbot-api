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

Names, parameters, defaults and behaviour are those of Kurigram 2.2.28: handler groups, `StopPropagation`, plugins, the Markdown with `**`, `__`, `--`, `~~` and `||`, `message.text.markdown`, bound methods such as `message.reply_text`, and the classes of all errors. A `FloodWait` of up to 10 seconds is waited for, a longer one is raised. `sleep_threshold` changes that, for the client or for one `invoke`.

## One program for all bots

Connections, encryption, updates and storage are the work of one small program in the background. The first client starts it, all other clients on the computer use the same one, also those of other Python programs. A minute after the last client it ends.

Every bot has an encrypted database of its own. The [settings](settings.md) in the `.env` beside them count for all of them, and so does the [log](logs.md) there. The folder is

* `Client(folder="/data/bots")`, if you give one
* else `USERBOT_API_FOLDER` from the environment
* else `telegram_userbot_api` in the `workdir`, or beside the name in `Client("/data/bots/shop")`. While the program is stopped you can move it, as you would move a `.session` file
* else `~/.local/share/telegram_userbot_api`

Only clients with the same folder share one program.

`download_media()` puts files where Kurigram does, into `downloads` in the `workdir`. `Client(download_dir="/data/files")` changes that for all downloads, relative paths then count from there.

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

* **The login.** Old `.session` files are not read. Give `session_string` once, for a user or a bot: `export_session_string()` of the old program writes it. Or log in again, a bot does that by itself with its token. The old program must no longer run.
* **`file_id`.** Those saved by Pyrogram, Kurigram or the Bot API work here. The ones you get here are longer and work only here.
* `export_session_string()` gives a string that Pyrogram and Kurigram read as well. [Never use it in two places at once](login.md#take-a-login-with-you).
* The inside of a Kurigram client does not exist here: no `client.session`, no `client.media_sessions`, and of `client.storage` only `get_peer_by_id()`. If you had code that repairs a connection, put `await app.reconnect()` in its place. It is rarely needed, the connection repairs itself.
* `proxy`, `transport` and `protocol_factory` work, with [more kinds of proxies](proxies.md).
* `init_connection_params`, `connection_factory`, `storage_engine`, `in_memory`, `takeout`, `device_model`, `app_version` and the sizes of caches are accepted and ignored.
