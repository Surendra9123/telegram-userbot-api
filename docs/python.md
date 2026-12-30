---
title: Python
description: Install the Python package, log in and write the first program
nav_order: 1.1
---

# Python

The package brings the finished program along. There is nothing to compile, no server to start and nothing else to install. It works on Linux, Windows and macOS with Python 3.9 or newer.

```bash
pip install telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v0.7.0
```

## The first program

Save this as `bot.py`:

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

Start it with `python bot.py`. The first time it asks for

1. `api_id` and `api_hash`, which you get at [my.telegram.org](https://my.telegram.org) under "API development tools"
2. your phone number, the code Telegram sends you, and your two-step password if you have one

Then write `.ping` in any chat. Ctrl+C ends the program. From the second start on it asks nothing.

{: .warning }
The folder `my_account` contains your login. Whoever has it can use your account. Never open the same account with a copy of the folder on two computers, Telegram then logs it out.

## Send

```python
with app:
    app.send_message("me", "Hello")
    app.send_message("@friend", "<b>Bold</b> and <a href='https://example.com'>a link</a>", parse_mode="HTML")
    app.send_photo("@friend", "cat.jpg", caption="My cat")
    app.send_document("me", b"some text", caption="From memory")
```

`"me"` is the chat with yourself, "Saved Messages". A chat is a number, a `"@username"` or a link such as `"https://t.me/telegram"`. A file is a path, an address on the web, bytes, an open file or a `file_id`.

Text is sent as it is. For formatting give `parse_mode`, or once for everything: `Client("my_account", parse_mode="HTML")`. Also possible: `"MarkdownV2"`.

`with app:` starts the client and stops it at the end. Without it, the first call starts it.

## Receive

A handler gets the message, or the client and the message, if it has two parameters:

```python
@app.on_message(filters.private & filters.incoming & filters.photo)
def keep(client, message):
    path = message.download()
    message.reply(f"Saved as {path}")
```

Only the first handler whose filter fits gets the message. If nothing but one simple thing should happen, no function is needed, and nothing answers faster:

```python
app.on_message(filters.me & filters.command("ping")).reply("pong")
app.on_message(filters.chat("@news") & filters.contains("sale")).forward("me")
```

There are handlers for edited and deleted messages, albums, reactions, stories, typing, calls, join requests and [much more](handlers.md). The same page explains groups, questions with `ask`, errors, and handlers in several files.

Messages that arrive while your program is not running are handed over at the next start. `Client("my_account", skip_updates=True)` leaves them out.

### Filters

| Filter | Fits |
|---|---|
| `me`, `incoming` | Written by you, written by others. |
| `private`, `group`, `channel` | The kind of chat. |
| `chat("@name")`, `user([123, "@name"])` | Certain chats, certain people. |
| `command("ping")` | `.ping` and `/ping`, the words are then in `message.command`. |
| `command("ping", prefixes="!")` | `!ping` |
| `regex(r"(\d+) euros")` | The result is then in `message.matches`. |
| `contains(["sale", "discount"])` | One of these words is somewhere in the text. |
| `field("document.mime_type", "application/pdf")` | Any field, with one of these values. |
| `create(function)` | Your own function says yes. |
| `text`, `caption`, `photo`, `video`, `audio`, `voice`, `document`, `animation`, `sticker`, `video_note`, `location`, `venue`, `contact`, `poll`, `dice`, `media`, `media_group` | The content. |
| `reply`, `quote`, `forwarded`, `edited`, `mentioned`, `bot`, `via_bot`, `sender_chat`, `forum`, `topic`, `linked_channel`, `media_spoiler` | Other properties. |
| `service`, `new_chat_members`, `left_chat_member`, `new_chat_title`, `new_chat_photo`, `pinned_message` | Messages of Telegram about the chat. |

Combine them with `&` (and), `|` (or) and `~` (not). A function works as a filter too: `lambda message: message.text == "hi"`.

### What a message can do

`reply`, `reply_photo`, `reply_video`, `reply_document`, `reply_audio`, `reply_voice`, `reply_sticker`, `reply_media_group`, `answer` (without a quote), `edit`, `edit_caption`, `edit_media`, `delete`, `forward("me")`, `copy("me")`, `copy_media_group("me")`, `pin`, `unpin`, `react("👍")`, `read`, `click`, `vote`, `stop_poll`, `translate`, `transcribe`, `ask`, `download`.

A chat, a person, a story, a call and the others have such methods too, for example `message.chat.mute()` or `message.from_user.block()`.

`print(message)` shows everything that is in it. The names are the ones of the [Bot API](https://core.telegram.org/bots/api#message), only `from` is called `from_user`. What a message does not have is `None`.

## Read chats

```python
for message in app.history("@telegram", limit=200):
    print(message.date, message.text)

for message in app.search("@telegram", "premium", limit=20):
    print(message.id, message.text)

for one in app.chats():
    print(one.chat.id, one.chat.full_name)

for member in app.members("@my_group"):
    print(member.user.full_name)
```

They fetch page by page. Without `limit` they go on to the end.

## With async

Every call also works with `await`. Both kinds of handlers can be used in one program:

```python
import asyncio

@app.on_message(filters.private & filters.command("wait"))
async def wait(message):
    await asyncio.sleep(3)
    await message.reply("Here I am")

async def main():
    async with app:
        await app.send_message("me", "Hello")
        async for message in app.history("me", limit=10):
            print(message.text)

app.run(main())
```

{: .note }
Inside `async def` never forget the `await`. In a plain `def` there is no `await`, the call itself waits for the answer.

## All methods

Every method of this API is there, written with underscores: [getChatHistory](user-methods.md) is `app.get_chat_history(…)`, [sendPoll](bot-methods.md) is `app.send_poll(…)`. Your editor shows them with all parameters. What comes back is explained under [Types](types.md), with the same names: `message.chat.title`. [Any other method of Telegram](raw.md) works with `invoke`:

```python
app.invoke("messages.getHistory", peer="@telegram", limit=3)
```

## Errors

```python
from telegram_userbot_api import ApiError, FloodWait

try:
    app.send_message("@nobody", "Hello")
except FloodWait as problem:
    print("Telegram wants a break of", problem.retry_after, "seconds")
except ApiError as problem:
    print(problem.code, problem.description)
```

If Telegram asks for a break of up to 60 seconds, the call waits and tries again by itself. Change this with `sleep_threshold`.

One error is special: `OutcomeUnknown`, a kind of `ApiError`. The connection or the program inside broke off after the request was on its way, so nobody can say whether it was carried out. Look before you repeat it, or a message may be sent twice.

An error in a handler is printed and the program goes on. After an outage it connects again by itself and fetches what was missed.

## Settings of the client

| Setting | Usual value | |
|---|---|---|
| `api_id`, `api_hash` | asked for at the first start | also from the environment as `API_ID` and `API_HASH` |
| `bot_token` | | logs in a [bot](bots.md) |
| `phone_number`, `password` | asked for | for a login without questions, only the code is still needed |
| `session_string` | | go on with a login of a user or bot, [taken from here](login.md#take-a-login-with-you), Pyrogram, Kurigram or Telethon. Stop the old program first |
| `proxy`, `transport` | those in the settings | one [proxy](proxies.md) or several |
| `test_mode` | `False` | log in on Telegram's test servers |
| `parse_mode` | plain text | `"HTML"` or `"MarkdownV2"` |
| `skip_updates` | `False` | leave out what arrived while the program was not running |
| `sleep_threshold` | `60` | the longest break in seconds that is waited for by itself |
| `workers` | `16` | how many handlers without `async` run at the same time |
| `in_order` | `False` | the messages of a chat [one after the other](handlers.md#one-after-the-other) |
| `workdir` | the current folder | [where the folder of the account is](#where-login-and-files-are) |
| `download_dir` | `downloads` in the current folder | where `download()` puts files |
| `plugins` | | a folder with files full of [handlers](handlers.md#several-files) |

Everything else, such as limits and the log, can be written into `my_account/.env`, see [Settings](settings.md). To see what the client does, look into its [log](logs.md).

## Where login and files are

Both can be anywhere:

```python
app = Client("shop", workdir="/data/logins", download_dir="/data/files")
app = Client("~/logins/shop")

app.download(message)                    # /data/files/photo.jpg
app.download(message, "today/")          # /data/files/today/photo.jpg
app.download(message, "/tmp/first.jpg")  # /tmp/first.jpg
```

The folder of the account, here `/data/logins/shop`, holds everything that belongs to the login. While the program is stopped you can move it to another place or another computer. Never use a copy at the same time as the first one, Telegram ends such a login.

Without `download_dir` a relative path counts from the current folder. If the task that waits for a download is cancelled, also by `asyncio.wait_for`, the download ends and the unfinished file is deleted.

## Several accounts

```python
from telegram_userbot_api import Client, compose

compose([Client("first"), Client("second")])
```

## Keep it running

On a Linux server make it a service in `/etc/systemd/system/mybot.service`. Start it once by hand before, to log in:

```ini
[Unit]
Description=My bot
Wants=network-online.target
After=network-online.target

[Service]
WorkingDirectory=/opt/mybot
ExecStart=/usr/bin/python3 bot.py
Restart=always

[Install]
WantedBy=multi-user.target
```

```bash
systemctl enable --now mybot
```

{: .warning }
Telegram bans accounts that send in bulk or write to many strangers. See [Limits](behaviour.md#limits).
