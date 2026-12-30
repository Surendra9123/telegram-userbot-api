---
title: Quick start
about: Install the package, log in and write the first program.
for: packages
---

The package brings the finished program along. There is nothing to compile, no server to start and nothing else to install.

## Install

::: python
```bash
pip install --force-reinstall telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v%version%
```
:::

::: javascript
```bash
npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v%version%/telegram-userbot-api-%version%.tgz
```
:::

It works on Linux, Windows and macOS with {{Python 3.9||Node.js 20.19}} or newer. {{||Types for TypeScript are included.}} The same command replaces an older version.

## Write the first program

Save this as `{{bot.py||bot.mjs}}`:

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

```js
import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_account");

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  await message.reply("pong");
});

await app.run();
```

## Start it

::: python
```bash
python bot.py
```
:::

::: javascript
```bash
node bot.mjs
```
:::

The first time it asks for two things:

1. `api_id` and `api_hash`. You get both at [my.telegram.org](https://my.telegram.org) under "API development tools".
2. Your phone number, the code Telegram sends you, and your two-step password if you have one.

Then write `.ping` in any chat. Ctrl+C ends the program. From the second start on it asks nothing.

::: warning
The folder `my_account` contains your login. Whoever has it can use your account. Never open the same account with a copy of the folder on two computers, or Telegram logs it out.
:::

## Go on

* [Call methods](guide:calls): send texts and files, read chats.
* [Receive messages](guide:receiving): react to what others write.
* [Bots](guide:bots): the same with the token of a bot.
* [All methods](page:methods) and [types](page:types), each with an example.
