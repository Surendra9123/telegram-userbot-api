---
title: Inside
description: Folders, databases, tests and licence
nav_order: 14
---

# Inside

## Files

```text
start                 starts the program
login                 logs an account in, or in again
docs/                 the pages of this site
examples/             programs in many languages that use the API
packages/             the Python and the JavaScript package, with the layer for Pyrogram programs in
                      `python/telegram_userbot_api/compat`: `methods.txt` lists the methods with their parameters,
                      `types.txt` every type they answer with, `build.py` makes the code for both from them.
                      Fixed values are in the file `constants` of each package.
                      `docs.py` makes the pages about the types. GitHub builds the packages for all systems
.env.example          every setting with its usual value, for a new data/.env
data/.env             settings, `start` creates it
data/accounts/        one encrypted database per account: login, known chats, waiting updates
data/accounts.key     the key to them (secret!)
data/userbot_api.log  log, older ones end in .1, .2 and so on
source/setup          builds the program, `bash source/setup test` runs all tests
source/src/main.rs    start and end of the program
source/src/config.rs  the settings and their usual values
source/src/constants  fixed values in one place: limits, waits, formats, names of Telegram, texts
source/src/server     the ways to reach it: http, pipe, terminal (`login` and `call`), and the admin methods
source/src/methods    every method, one folder per subject: messages, chats, account, bots, stickers, money,
                      and `table.rs`, the simple ones as one line each
source/src/shapes     Telegram's objects to those of the Bot API: messages, files, buttons, gifts, rich messages
source/src/text       HTML, Markdown and their entities
source/src/updates    order of the updates, gaps, getUpdates, webhook, filters and actions of the handlers
source/src/accounts   accounts, logins, known chats, limits
source/src/files      file ids, uploads, downloads, other data centers
source/src/schema     Telegram's types to JSON and back
source/src/engine     sessions, key exchange, encryption
source/src/engine/network  addresses of Telegram, connections, their transports and disguises, proxies
source/src/storage    the databases, their encryption and compression
source/src/utils      time and random numbers, log, web links, what is different on Linux, macOS and Windows
source/raw_docs.py    makes the pages of the raw methods from `api.tl`, GitHub runs it for this site
source/bench          compares the speed with Python libraries, GitHub runs it for this site
source/schema         `api.tl`, the list of Telegram's types, `methods.txt`, the descriptions of the raw methods,
                      and `pack.words`, common pieces of updates for the compression.
                      Never change `pack.words`: stored updates could no longer be read
```

## Databases

Every account has its own file. Damage to one does not touch the others: what is still readable is moved to a new file, the old one stays as `….db.damaged`.

The files alone are useless without `data/accounts.key`. Whoever can read the whole `data` folder can use the accounts. If the key is lost, every account must log in again, so back up the key together with the folder.

## Connections

* The addresses of Telegram's data centers are asked from Telegram, kept in the database and asked again when they are too old.
* If the first address does not answer at once, the next one is tried next to it, over IPv4 and IPv6. The first one that answers is used.
* All connections of one login use the same network and the same proxy. Telegram ends logins that come from two places at once.
* A connection that stays silent is noticed by its missing pings and replaced. What was not answered is sent again under the same number, so nothing is done twice.
* Packets that are too old, repeated, or for another session are refused.
* With a [proxy](proxies.md) nothing ever goes around it.

## Tests

```bash
bash source/setup test
```

They run in a closed network against a fake Telegram and never touch real accounts. Every answer in them is compared with the [types](types.md): a field that is not explained there, or is missing, is an error. Two of the tests call every single method, as a user and as a bot, with answers of every kind.
The examples are tested along with it, as far as their languages are installed on the computer.

## Speed

```bash
sudo bash source/setup speed result.json
```

It compares processor time and memory with two Python libraries, in the same closed network. The results are on the page [Speed](https://surendra9123.github.io/telegram-userbot-api/speed/).

## Licence

The project is under the [MIT License](https://github.com/Surendra9123/telegram-userbot-api/blob/main/LICENSE).

Thanks to [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust this project builds on. From it come

* the list of all types and methods of Telegram, `source/schema/api.tl`
* `grammers-tl-types`, the messages of the MTProto protocol itself
* `grammers-tl-parser`, which reads the list, so that every method can be called by its name

How connections, sessions and logins behave in unusual cases was learned from [TDLib](https://github.com/tdlib/td), Telegram's own library. The names of the layer for Pyrogram programs are those of [Kurigram](https://github.com/kurigram-org/kurigram). No code comes from either of them.

grammers itself is licensed under MIT or Apache 2.0, at your choice. The copy of its licence is in `source/schema/LICENSE-MIT`.
