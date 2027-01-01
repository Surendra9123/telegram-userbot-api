# Telegram Userbot API

Programs for Telegram **user accounts and bots**, in a few lines and very fast. For Python, JavaScript and every other language, on Linux, Windows and macOS. Nothing has to be compiled.

**[Documentation][docs]** · [Python][python] · [JavaScript][javascript] · [Other languages][languages] · [Telegram's own methods][raw] · [Examples](examples/README.md)

| You write | You need | Start here |
|---|---|---|
| Python | one package | [Python](#python) |
| JavaScript or TypeScript | one package | [JavaScript](#javascript) |
| PHP, Ruby, Go, Java, C#, Rust, Bash or anything else | one file, **no server** | [Every other language](#every-other-language) |
| Several programs that share accounts, or a Bot API library | a server like the Bot API | [HTTP server](#http-server) |

The methods are the same everywhere: over 500, named like those of the Bot API.

## Python

```bash
pip install --force-reinstall telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v0.8.12
```

The same command replaces an older version.

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

The first start asks for your `api_id` and `api_hash` from [my.telegram.org](https://my.telegram.org), your phone number and the code. Then write `.ping` in any chat.

Simple things need no function. This runs completely inside the program, written in Rust, and never visits Python:

```python
app.on_message(filters.chat("@news") & filters.contains("sale")).forward("me")
app.on_call().decline().send("I cannot talk now, please write to me.")
```

[Quick start][python] · [Methods][python-methods] · [Handlers][python-handlers] · [Types][python-types]

### Coming from Pyrogram or Kurigram

Your program can stay as it is. Only the import is another one:

```python
from telegram_userbot_api.compat import Client, filters
```

All bots on a computer then share one small program, which saves most of the memory. [What to know about it][pyrogram]

## JavaScript

```bash
npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v0.8.12/telegram-userbot-api-0.8.12.tgz
```

```js
import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_account");

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  await message.reply("pong");
});

await app.run();
```

Save it as `bot.mjs` and start it with `node bot.mjs`. Types for TypeScript are included.

[Quick start][javascript] · [Methods][javascript-methods] · [Handlers][javascript-handlers] · [Types][javascript-types]

## Every other language

One file, nothing to install and no server to keep running. Log in once, then call any method from the shell:

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
./userbot_api login my_data
./userbot_api call my_data sendMessage chat_id=me text=Hello
```

Your own program starts it with `pipe` and exchanges lines of JSON with it, the way TDLib is used:

```text
./userbot_api pipe my_data
→ {"id":1,"method":"sendMessage","params":{"chat_id":"me","text":"Hello"}}
← {"id":1,"ok":true,"result":{"message_id":42,"date":1798416000,"text":"Hello",…}}
→ {"id":2,"method":"receiveUpdates"}
← {"account":1001,"update":{"update_id":7,"message":{…}}}
```

| Language | Documentation | Complete program |
|---|---|---|
| PHP | [First program][php] | [solo.php](examples/php/solo.php) |
| Ruby | [First program][ruby] | [solo.rb](examples/ruby/solo.rb) |
| Go | [First program][go] | [solo.go](examples/go/solo.go) |
| Java | [First program][java] | [Solo.java](examples/java/Solo.java) |
| C# | [First program][csharp] | [solo.cs](examples/csharp/solo.cs) |
| Rust | [First program][rust] | [solo.rs](examples/rust/src/bin/solo.rs) |
| Bash | [First program][bash] | [solo.sh](examples/bash/solo.sh) |
| Shell | [Command line][shell] | |
| Any other | [Requests and answers][protocol] | |

The files for ARM, macOS and Windows are in the [latest release](https://github.com/Surendra9123/telegram-userbot-api/releases/latest).

## HTTP server

You only need it if several programs or computers share the accounts, or for a Bot API library such as aiogram or grammY. On Linux:

```bash
git clone https://github.com/Surendra9123/telegram-userbot-api.git
cd telegram-userbot-api
bash start
```

The first start builds the program, which takes about 2 minutes, and creates `data/.env` with [every setting](.env.example) explained in it. Fill in `API_ID` and `API_HASH`, start it again, and log in from a second terminal:

```bash
bash login
```

It shows the token of the account. **A token gives full control of the account. Keep it like a password.** The server can only be reached from this computer, until you [open it to others][public].

[Start the server][server] · [Requests][http] · [Webhooks][webhooks] · [Bot API libraries][libraries]

## What it can do

* **Everything an account can do.** Read chats and their history, search, join, react, post stories, schedule messages, press the buttons of bots, manage folders and privacy.
* **Bots too.** They [log in with their token][bots] and need no Bot API server: buttons, inline mode, payments, business accounts.
* **Handlers in Rust.** What fits none of your filters never reaches your own program, so a busy account costs almost nothing.
* **What is new in Telegram.** [Rich messages][rich] with tables and headings, [gifts, Telegram Stars and the wallet][money], newsfeed.
* **All of Telegram.** Every method of the Telegram API can be [called directly][raw], with an example for each.
* **Big files.** Up to 2 GB, with Telegram Premium 4 GB, with [progress and streams][files].
* **Through firewalls.** SOCKS, HTTP, MTProto and web [proxies][proxies]. Of several, the quickest that works is used.
* **Nothing gets lost.** Updates survive a crash, and what was missed in an outage is [fetched afterwards][behaviour].
* **Many accounts.** Each has its own encrypted database and its own limits.

## Speed

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://surendra9123.github.io/telegram-userbot-api/speed-dark.svg">
  <img src="https://surendra9123.github.io/telegram-userbot-api/speed-light.svg" alt="Processor time, memory and start compared with the Python libraries Kurigram and Telethon">
</picture>

GitHub measures this again whenever the program changes. [All numbers and how they are measured][speed]

## Careful

Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots. See [Limits][limits].

## Take part

[Inside][inside] explains the folders, the databases and the tests. `bash source/setup test` runs all tests against a fake Telegram, and `bash source/setup docs` builds the documentation from the guides in [docs](docs), the lists in [packages](packages) and the code.

## Licence

The project is under the [MIT License](LICENSE).

Thanks to [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust this project builds on. From it come

* the list of all types and methods of Telegram, `source/schema/api.tl`
* `grammers-tl-types`, the messages of the MTProto protocol itself
* `grammers-tl-parser`, which reads the list, so that every method can be called by its name

grammers itself is licensed under MIT or Apache 2.0, at your choice. Its parts and its licence are in `source/grammers`.

[docs]: https://surendra9123.github.io/telegram-userbot-api/
[raw]: https://surendra9123.github.io/telegram-userbot-api/raw/
[python]: https://surendra9123.github.io/telegram-userbot-api/python/
[python-methods]: https://surendra9123.github.io/telegram-userbot-api/python/methods/
[python-handlers]: https://surendra9123.github.io/telegram-userbot-api/python/handlers/
[python-types]: https://surendra9123.github.io/telegram-userbot-api/python/types/
[pyrogram]: https://surendra9123.github.io/telegram-userbot-api/python/pyrogram/
[bots]: https://surendra9123.github.io/telegram-userbot-api/python/bots/
[javascript]: https://surendra9123.github.io/telegram-userbot-api/javascript/
[javascript-methods]: https://surendra9123.github.io/telegram-userbot-api/javascript/methods/
[javascript-handlers]: https://surendra9123.github.io/telegram-userbot-api/javascript/handlers/
[javascript-types]: https://surendra9123.github.io/telegram-userbot-api/javascript/types/
[languages]: https://surendra9123.github.io/telegram-userbot-api/languages/
[php]: https://surendra9123.github.io/telegram-userbot-api/languages/php/
[ruby]: https://surendra9123.github.io/telegram-userbot-api/languages/ruby/
[go]: https://surendra9123.github.io/telegram-userbot-api/languages/go/
[java]: https://surendra9123.github.io/telegram-userbot-api/languages/java/
[csharp]: https://surendra9123.github.io/telegram-userbot-api/languages/csharp/
[rust]: https://surendra9123.github.io/telegram-userbot-api/languages/rust/
[bash]: https://surendra9123.github.io/telegram-userbot-api/languages/bash/
[shell]: https://surendra9123.github.io/telegram-userbot-api/languages/shell/
[protocol]: https://surendra9123.github.io/telegram-userbot-api/languages/protocol/
[server]: https://surendra9123.github.io/telegram-userbot-api/languages/server/
[http]: https://surendra9123.github.io/telegram-userbot-api/languages/http/
[webhooks]: https://surendra9123.github.io/telegram-userbot-api/languages/webhooks/
[libraries]: https://surendra9123.github.io/telegram-userbot-api/languages/libraries/
[public]: https://surendra9123.github.io/telegram-userbot-api/languages/public/
[rich]: https://surendra9123.github.io/telegram-userbot-api/languages/rich/
[money]: https://surendra9123.github.io/telegram-userbot-api/languages/money/
[proxies]: https://surendra9123.github.io/telegram-userbot-api/languages/proxies/
[files]: https://surendra9123.github.io/telegram-userbot-api/python/files/#progress
[behaviour]: https://surendra9123.github.io/telegram-userbot-api/languages/behaviour/
[limits]: https://surendra9123.github.io/telegram-userbot-api/languages/limits/
[speed]: https://surendra9123.github.io/telegram-userbot-api/languages/speed/
[inside]: https://surendra9123.github.io/telegram-userbot-api/languages/inside/
