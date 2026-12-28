# Telegram Userbot API

An HTTP server that lets programs use Telegram **user accounts** the way the Bot API lets them use bots.
It speaks Telegram's own protocol (MTProto) itself, with Telegram's types from [grammers](https://codeberg.org/Lonami/grammers).

**Documentation: https://surendra9123.github.io/telegram-userbot-api/**

    curl http://127.0.0.1:8090/user<token>/sendMessage -d chat_id=me -d text=Hello

* Works with every language that can send an HTTP request, and with Bot API libraries such as aiogram and grammY
* Can also be used [without a server](docs/pipe.md), the way TDLib is used: a program starts it and exchanges lines of JSON with it
* Reads chats and their history, searches, joins, presses the buttons of bots, schedules messages
* Reaches every method of the Telegram API directly, [with an example for each](https://surendra9123.github.io/telegram-userbot-api/raw/)
* Sends and downloads files up to 2 GB, with Telegram Premium 4 GB
* Stores updates before it hands them out, and fetches what was missed after an outage
* Every account has its own encrypted database and its own limits

## Start

You need Linux on a 64-bit Intel or AMD computer.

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
| [Start](docs/start.md) | install, run as a service, update |
| [Log in](docs/login.md) | phone number, QR code, existing session |
| [Requests](docs/requests.md) | address, parameters, errors, Bot API libraries |
| [Without a server](docs/pipe.md) | use the program alone, without HTTP |
| [Methods](docs/methods.md) | [of the Bot API](docs/bot-methods.md), [for user accounts](docs/user-methods.md), [any other](docs/raw.md), [access hashes](docs/access-hashes.md) |
| [Files](docs/files.md) | send and download |
| [Updates](docs/updates.md) | `getUpdates` and webhooks |
| [Settings](docs/settings.md) | every setting with its usual value |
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
