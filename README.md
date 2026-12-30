# Telegram Userbot API

Programs for Telegram **user accounts and bots**, in a few lines and very fast.

```python
from telegram_userbot_api import Client, filters

app = Client("my_account")

@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")

app.run()
```

The first start asks for your phone number and the code. Then write `.ping` in any chat.

Simple things need no function. This runs completely inside the program, written in Rust, and never visits Python:

```python
app.on_message(filters.chat("@news") & filters.contains("sale")).forward("me")
app.on_call().decline().send("I cannot talk now, please write to me.")
```

**Documentation: https://surendra9123.github.io/telegram-userbot-api/**

There are four ways to use it, all with the same methods. **Only the last one needs a running server:**

| | Install | For |
|---|---|---|
| [Python](https://surendra9123.github.io/telegram-userbot-api/python/) | `pip install telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v0.7.0` | the easiest start, works like Pyrogram |
| [JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/) | `npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v0.7.0/telegram-userbot-api-0.7.0.tgz` | the same for Node.js, with types |
| [The program itself](https://surendra9123.github.io/telegram-userbot-api/languages/) | unpack one [file](https://github.com/Surendra9123/telegram-userbot-api/releases/latest) | every other language, **without a server**: your program starts it, and shell scripts call it |
| [Server](https://surendra9123.github.io/telegram-userbot-api/languages/server/) | `git clone`, then `bash start` | many programs or computers, Bot API libraries: an HTTP server like the Bot API |

Everything is finished for Linux, Windows and macOS. Nothing has to be compiled.

* Speaks Telegram's own protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers)
* Works with every language: those that can start a program need no server, and the server works with all that can send an HTTP request, also with Bot API libraries such as aiogram and grammY
* [Handlers](https://surendra9123.github.io/telegram-userbot-api/python/handlers/) for messages, albums, reactions, stories, calls, join requests and more. Filters and simple actions run in Rust, so what you do not want never reaches Python or JavaScript
* Reads chats and their history, searches, joins, presses the buttons of bots, schedules messages, posts stories, manages folders and privacy
* [Bots](https://surendra9123.github.io/telegram-userbot-api/python/bots/) log in with their token and need no Bot API server: buttons, inline mode, payments, business accounts
* [Programs written for Pyrogram or Kurigram](https://surendra9123.github.io/telegram-userbot-api/python/pyrogram/) run with another import. All bots on a computer share one small program
* Knows what is new in Telegram: [rich messages](https://surendra9123.github.io/telegram-userbot-api/languages/rich/) with tables and headings, [gifts, Telegram Stars and the wallet](https://surendra9123.github.io/telegram-userbot-api/languages/money/), newsfeed
* Goes through SOCKS, HTTP, MTProto and web [proxies](https://surendra9123.github.io/telegram-userbot-api/languages/proxies/), and changes to the quickest one that works
* Reaches every method of the Telegram API directly, [with an example for each](https://surendra9123.github.io/telegram-userbot-api/raw/)
* Sends and downloads files up to 2 GB, with Telegram Premium 4 GB
* Loses no update in a crash, and fetches what was missed after an outage
* Every account has its own encrypted database and its own limits

## Every language, without a server

One file, nothing to install and nothing to keep running. This logs in, which asks for phone number, code and password or for the token of a bot, and sends a message from the shell:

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

Ready to copy, each a complete program: [Bash](examples/bash/solo.sh), [C#](examples/csharp/solo.cs), [Go](examples/go/solo.go), [Java](examples/java/Solo.java), [JavaScript](examples/javascript/solo.mjs), [PHP](examples/php/solo.php), [Python](examples/python/solo.py), [Ruby](examples/ruby/solo.rb), [Rust](examples/rust/src/bin/solo.rs). [More about it](https://surendra9123.github.io/telegram-userbot-api/languages/protocol/)

## Start the server

You only need it if several programs or computers share the accounts, or for a Bot API library. You need Linux. For another system take the finished program from the [releases](https://github.com/Surendra9123/telegram-userbot-api/releases).

    git clone https://github.com/Surendra9123/telegram-userbot-api.git
    cd telegram-userbot-api
    bash start

The first start builds the program (about 2 minutes; a missing Rust compiler is downloaded) and creates `data/.env` with every setting explained in it, the same as [.env.example](.env.example). Fill in `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), start it again, and log in from a second terminal:

    bash login

It shows the token of the account. **A token gives full control of the account. Keep it like a password.**

The server listens on `http://127.0.0.1:8090` and can only be reached from this computer, until you [open it to others](https://surendra9123.github.io/telegram-userbot-api/languages/public/).

## Speed

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://surendra9123.github.io/telegram-userbot-api/speed-dark.svg">
  <img src="https://surendra9123.github.io/telegram-userbot-api/speed-light.svg" alt="Processor time, memory and start compared with the Python libraries Kurigram and Telethon">
</picture>

GitHub measures this again whenever the program changes. [All numbers and how they are measured](https://surendra9123.github.io/telegram-userbot-api/languages/speed/)

## Documentation

Every language has its own documentation. Choose yours, or change to the same page in another language at the top of every page:

**[Python](https://surendra9123.github.io/telegram-userbot-api/python/)** · **[JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/)** · [PHP](https://surendra9123.github.io/telegram-userbot-api/languages/php/) · [Ruby](https://surendra9123.github.io/telegram-userbot-api/languages/ruby/) · [Go](https://surendra9123.github.io/telegram-userbot-api/languages/go/) · [Java](https://surendra9123.github.io/telegram-userbot-api/languages/java/) · [C#](https://surendra9123.github.io/telegram-userbot-api/languages/csharp/) · [Rust](https://surendra9123.github.io/telegram-userbot-api/languages/rust/) · [Bash](https://surendra9123.github.io/telegram-userbot-api/languages/bash/) · [Shell](https://surendra9123.github.io/telegram-userbot-api/languages/shell/) · [HTTP](https://surendra9123.github.io/telegram-userbot-api/languages/server/?lang=http) · [any other](https://surendra9123.github.io/telegram-userbot-api/languages/protocol/)

| | Python | JavaScript | Other languages |
|---|---|---|---|
| Quick start | [Python](https://surendra9123.github.io/telegram-userbot-api/python/) | [JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/) | [all](https://surendra9123.github.io/telegram-userbot-api/languages/) |
| Every method, with an example | [Python](https://surendra9123.github.io/telegram-userbot-api/python/methods/) | [JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/methods/) | [all](https://surendra9123.github.io/telegram-userbot-api/languages/methods/) |
| Types, every field explained | [Python](https://surendra9123.github.io/telegram-userbot-api/python/types/) | [JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/types/) | [all](https://surendra9123.github.io/telegram-userbot-api/languages/types/) |
| Messages and other updates | [handlers](https://surendra9123.github.io/telegram-userbot-api/python/handlers/) | [handlers](https://surendra9123.github.io/telegram-userbot-api/javascript/handlers/) | [updates](https://surendra9123.github.io/telegram-userbot-api/languages/updates/) |
| Settings | [Python](https://surendra9123.github.io/telegram-userbot-api/python/settings/) | [JavaScript](https://surendra9123.github.io/telegram-userbot-api/javascript/settings/) | [all](https://surendra9123.github.io/telegram-userbot-api/languages/settings/) |

For all of them: [the methods of Telegram itself](https://surendra9123.github.io/telegram-userbot-api/raw/), [speed](https://surendra9123.github.io/telegram-userbot-api/languages/speed/), [what it takes care of](https://surendra9123.github.io/telegram-userbot-api/languages/behaviour/), [the inside](https://surendra9123.github.io/telegram-userbot-api/languages/inside/), and complete [examples](examples/README.md).

The pages are made from the guides in [docs](docs), the lists in [packages](packages) and the code: `bash source/setup docs`.

Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots.

## Licence

The project is under the [MIT License](LICENSE).

Thanks to [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust this project builds on. From it come

* the list of all types and methods of Telegram, `source/schema/api.tl`
* `grammers-tl-types`, the messages of the MTProto protocol itself
* `grammers-tl-parser`, which reads the list, so that every method can be called by its name

grammers itself is licensed under MIT or Apache 2.0, at your choice. The copy of its licence is in `source/schema/LICENSE-MIT`.
