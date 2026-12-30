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
| [Python](docs/python.md) | `pip install telegram-userbot-api --no-index --find-links https://github.com/Surendra9123/telegram-userbot-api/releases/expanded_assets/v0.7.0` | the easiest start, works like Pyrogram |
| [JavaScript](docs/javascript.md) | `npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v0.7.0/telegram-userbot-api-0.7.0.tgz` | the same for Node.js, with types |
| [The program itself](docs/pipe.md) | unpack one [file](https://github.com/Surendra9123/telegram-userbot-api/releases/latest) | every other language, **without a server**: your program starts it, and shell scripts call it |
| [Server](docs/start.md) | `git clone`, then `bash start` | many programs or computers, Bot API libraries: an HTTP server like the Bot API |

Everything is finished for Linux, Windows and macOS. Nothing has to be compiled.

* Speaks Telegram's own protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers)
* Works with every language: those that can start a program need no server, and the server works with all that can send an HTTP request, also with Bot API libraries such as aiogram and grammY
* [Handlers](docs/handlers.md) for messages, albums, reactions, stories, calls, join requests and more. Filters and simple actions run in Rust, so what you do not want never reaches Python or JavaScript
* Reads chats and their history, searches, joins, presses the buttons of bots, schedules messages, posts stories, manages folders and privacy
* [Bots](docs/bots.md) log in with their token and need no Bot API server: buttons, inline mode, payments, business accounts
* [Programs written for Pyrogram or Kurigram](docs/pyrogram.md) run with another import. All bots on a computer share one small program
* Knows what is new in Telegram: [rich messages](docs/rich.md) with tables and headings, [gifts, Telegram Stars and the wallet](docs/money.md), newsfeed
* Goes through SOCKS, HTTP, MTProto and web [proxies](docs/proxies.md), and changes to the quickest one that works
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

Ready to copy, each a complete program: [Bash](examples/bash/solo.sh), [C#](examples/csharp/solo.cs), [Go](examples/go/solo.go), [Java](examples/java/Solo.java), [JavaScript](examples/javascript/solo.mjs), [PHP](examples/php/solo.php), [Python](examples/python/solo.py), [Ruby](examples/ruby/solo.rb), [Rust](examples/rust/src/bin/solo.rs). [More about it](docs/pipe.md)

## Start the server

You only need it if several programs or computers share the accounts, or for a Bot API library. You need Linux. For another system take the finished program from the [releases](https://github.com/Surendra9123/telegram-userbot-api/releases).

    git clone https://github.com/Surendra9123/telegram-userbot-api.git
    cd telegram-userbot-api
    bash start

The first start builds the program (about 2 minutes; a missing Rust compiler is downloaded) and creates `data/.env` with every setting explained in it, the same as [.env.example](.env.example). Fill in `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), start it again, and log in from a second terminal:

    bash login

It shows the token of the account. **A token gives full control of the account. Keep it like a password.**

The server listens on `http://127.0.0.1:8090` and can only be reached from this computer, until you [open it to others](docs/public.md).

## Speed

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://surendra9123.github.io/telegram-userbot-api/speed-dark.svg">
  <img src="https://surendra9123.github.io/telegram-userbot-api/speed-light.svg" alt="Processor time, memory and start compared with the Python libraries Kurigram and Telethon">
</picture>

GitHub measures this again whenever the program changes. [All numbers and how they are measured](https://surendra9123.github.io/telegram-userbot-api/speed/)

## Documentation

The pages of the site are in [docs](docs/index.md):

| | |
|---|---|
| [Python](docs/python.md), [JavaScript](docs/javascript.md) | the packages: first program, filters, files, errors |
| [Any language, no server](docs/pipe.md) | the program itself: from the shell and from every language |
| [Coming from Pyrogram](docs/pyrogram.md) | bots and userbots for Pyrogram or Kurigram run with another import |
| [Handlers](docs/handlers.md) | what to react to, actions, groups, questions, several files |
| [Start the server](docs/start.md) | install, run as a service, update |
| [Log in](docs/login.md) | phone number, QR code, session string, token of a bot, and how to take a login with you |
| [Requests](docs/requests.md) | address, parameters, errors, Bot API libraries |
| [Methods](docs/methods.md) | [of the Bot API](docs/bot-methods.md), [for user accounts](docs/user-methods.md), [bots](docs/bots.md), [Stars, gifts and wallet](docs/money.md), [rich messages](docs/rich.md), [any other](docs/raw.md), [access hashes](docs/access-hashes.md) |
| [Types](docs/types.md) | what the methods answer with, every field explained |
| [Files](docs/files.md) | send and download |
| [Updates](docs/updates.md) | `getUpdates` and webhooks |
| [Proxies](docs/proxies.md) | SOCKS, HTTP, MTProto and web proxies, transports |
| [Settings](docs/settings.md) | every setting with its usual value |
| [Logs](docs/logs.md) | what the program did, and why something does not work |
| [Open it to others](docs/public.md) | limits, HTTPS, admin methods |
| [What it takes care of](docs/behaviour.md) | outages, missed updates, limits of user accounts |
| [Speed](https://surendra9123.github.io/telegram-userbot-api/speed/) | processor time and memory compared with Python libraries |
| [Examples](docs/examples.md) | [programs](examples/README.md) in Python, JavaScript, PHP, Ruby, Go, Java, C#, Rust and Bash |
| [Inside](docs/inside.md) | folders, databases, tests, licence |

Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots.

## Licence

The project is under the [MIT License](LICENSE).

Thanks to [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust this project builds on. From it come

* the list of all types and methods of Telegram, `source/schema/api.tl`
* `grammers-tl-types`, the messages of the MTProto protocol itself
* `grammers-tl-parser`, which reads the list, so that every method can be called by its name

grammers itself is licensed under MIT or Apache 2.0, at your choice. The copy of its licence is in `source/schema/LICENSE-MIT`.
