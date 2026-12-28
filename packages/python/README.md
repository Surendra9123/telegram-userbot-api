# telegram-userbot-api

Telegram **user accounts** in Python. Simple like Pyrogram, with a fast program inside: nothing to compile, nothing else to install.

    pip install telegram-userbot-api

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

Works on Linux, Windows and macOS with Python 3.9 or newer.

[Guide](https://surendra9123.github.io/telegram-userbot-api/python/) · [All methods](https://surendra9123.github.io/telegram-userbot-api/methods/) · [Source](https://github.com/Surendra9123/telegram-userbot-api)

The folder `my_account` contains your login. Keep it like a password. Telegram bans accounts that send in bulk or write to many strangers.
