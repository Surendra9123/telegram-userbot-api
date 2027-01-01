# telegram-userbot-api

Telegram **user accounts** in Python. Simple like Pyrogram, with a fast program inside: nothing to compile, nothing else to install.

    pip install --force-reinstall telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v0.8.12

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

The first start asks for your `api_id` and `api_hash` from [my.telegram.org](https://my.telegram.org), your phone number and the code. After that it starts by itself. Write `.ping` in any chat.

With `async def` it works the same way, just write `await` in front:

```python
@app.on_message(filters.private & filters.photo)
async def keep(client, message):
    path = await message.download()
    await message.reply(f"Saved as {path}")
```

If nothing but one simple thing should happen, no function is needed. This runs completely inside the program, without a line of Python:

```python
app.on_message(filters.chat("@news") & filters.contains("sale")).forward("me")
app.on_call().decline().send("I cannot talk now, please write to me.")
```

There are [handlers](https://surendra9123.github.io/telegram-userbot-api/python/handlers/) for messages, albums, reactions, stories, calls, join requests and more. What fits none of your filters never reaches Python, so even a very busy account needs little of the computer.

**Bots** work the same way, with the token of the bot, buttons, inline mode and payments: `Client("my_bot", bot_token="…")`. And a program written for Pyrogram or Kurigram [runs here with another import](https://surendra9123.github.io/telegram-userbot-api/python/pyrogram/), with a third of the memory.

Works on Linux, Windows and macOS with Python 3.9 or newer.

[Guide](https://surendra9123.github.io/telegram-userbot-api/python/) · [Handlers](https://surendra9123.github.io/telegram-userbot-api/python/handlers/) · [All methods](https://surendra9123.github.io/telegram-userbot-api/python/methods/) · [Source](https://github.com/Surendra9123/telegram-userbot-api)

The folder `my_account` contains your login. Keep it like a password. Telegram bans accounts that send in bulk or write to many strangers.
