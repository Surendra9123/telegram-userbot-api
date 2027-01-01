---
title: Pyrogram and Kurigram
about: A bot or userbot written for Pyrogram or Kurigram runs here with another import.
for: python
---

A program written for Pyrogram or [Kurigram](https://github.com/kurigram-org/kurigram) can stay as it is. The package has the same `Client`, `filters`, `enums`, `types`, `errors` and `raw` under another name:

```python
from telegram_userbot_api.compat import Client, filters, enums
from telegram_userbot_api.compat.types import InlineKeyboardMarkup, InlineKeyboardButton
from telegram_userbot_api.compat.errors import FloodWait, MessageNotModified
from telegram_userbot_api.compat.raw import functions, types as raw_types

app = Client(
    "my_bot",
    api_id=12345,
    api_hash="0123456789abcdef0123456789abcdef",
    bot_token="123456:AbC…",
)
keyboard = InlineKeyboardMarkup([[InlineKeyboardButton("Press", callback_data="yes")]])

@app.on_message(filters.command("start") & filters.private)
async def start(client, message):
    await message.reply_text("**Hello**", reply_markup=keyboard)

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
from pyrogram.types import *
```

Names, parameters, defaults and behaviour are those of Kurigram 2.2.28: handler groups, `StopPropagation`, plugins, the Markdown with `**`, `__`, `--`, `~~` and `||`, `message.text.markdown`, bound methods such as `message.reply_text`, and the classes of all errors. A `FloodWait` of up to 10 seconds is waited for, a longer one is raised. `sleep_threshold` changes that, for the client or for one `invoke`.

Two attributes are added to every error. `outcome_unknown` is `True` if the connection broke off after the request was on its way, so nobody can say whether Telegram carried it out. Look before you repeat it, or a message may be there twice. `proxy_refused` is `True` if the [proxy](guide:proxies) itself said no, so waiting does not help. The classes stay the same: both come as `ServiceUnavailable` or `InternalServerError`.

The rest of this documentation is about the package's own `Client`, which has fewer names and [actions](guide:actions).

## One program for all bots

Connections, encryption, updates and storage are the work of one small program in the background. The first client starts it, all other clients on the computer use the same one, also those of other Python programs. A minute after the last client it ends.

Every bot has an encrypted database of its own. The [settings](guide:settings) in the `.env` beside them count for all of them, and so does the [log](guide:logs) there. The folder is the first of these that is there:

1. `Client(folder="/data/bots")`.
2. `USERBOT_API_FOLDER` from the environment.
3. `telegram_userbot_api` in the `workdir`, or beside the name in `Client("/data/bots/shop")`. While the program is stopped you can move it, as you would move a `.session` file.
4. `~/.local/share/telegram_userbot_api`.

Only clients with the same folder share one program.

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

## Files

`download_media()` puts files where Kurigram does, into `downloads` in the `workdir`. `Client(download_dir="/data/files")` changes that for all downloads. Relative paths then count from there.

`progress` and `progress_args`, `stop_transmission()`, `in_memory` and `stream_media()` work as in Kurigram. `progress` is called up to ten times a second, however fast the connection is.

After an update of the package, start all programs again that use the same folder. Until then, those already running keep the older program in the background.

## What is different

* **The login.** Old `.session` files are not read. Give `session_string` once, for a user or a bot: `export_session_string()` of the old program writes it. Or log in again, a bot does that by itself with its token. The old program must no longer run.
* **`file_id`.** Those saved by Pyrogram, Kurigram or the Bot API work here, and those from here work in Kurigram. A bot gets the same ones as in Kurigram. For a user account they are longer, because they also say which message the file came from. So they still work when Telegram wants a newer one.
* **`file_unique_id`.** It is the same as in Kurigram. Before version 0.8.6 it was another one, so save it again if your program got it from this package.
* **Small things in messages.** `message.raw` is empty, and so are `manual` and `safe` of a link preview. `link_preview_options` is only there if the message has a preview. The `duration` of a video is a whole number, and the `date` of a file is that of its message.
* **Session strings.** `export_session_string()` gives a string that Pyrogram and Kurigram read as well. [Never use it in two places at once](guide:login#take-a-login-with-you).
* **The inside of a client.** There is no `client.session`, and of `client.storage` only `get_peer_by_id()`. If you had code that repairs a connection, put `await app.reconnect()` in its place. It is rarely needed, because the connection repairs itself.
* **Inner modules.** `pyrogram.utils`, `pyrogram.file_id`, `pyrogram.storage` and the files inside `pyrogram.types` and `pyrogram.errors` do not exist here. Import from `pyrogram.types` and `pyrogram.errors` themselves, also with `*`.
* **Other data centers.** To call a raw method in another one, use `client.media_sessions.get(dc_id).invoke(…)`. There is always a session for it, the program connects and logs in there by itself. `Session` and `Auth` from `compat.session` can be used in the same way, but there is no key in them.
* **Order.** As in Kurigram, several handlers run at the same time, and a later message can be ready before an earlier one. `workers=1` handles everything one after the other.
* **Proxies.** `proxy`, `transport` and `protocol_factory` work, with [more kinds of proxies](guide:proxies). Without `proxy` none is used, as in Pyrogram, also if one was given at an earlier start.
* **Without effect.** `init_connection_params`, `connection_factory`, `storage_engine`, `in_memory`, `takeout`, `device_model`, `app_version` and the sizes of caches are accepted and ignored.
