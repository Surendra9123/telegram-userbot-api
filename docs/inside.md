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
packages/             the Python and the JavaScript package: `methods.txt` lists the methods with their parameters,
                      `types.txt` every type they answer with, `build.py` makes the code for both from them.
                      `docs.py` makes the pages about the types. GitHub builds the packages for all systems
.env.example          every setting with its usual value, for a new data/.env
data/.env             settings, `start` creates it
data/accounts/        one encrypted database per account: login, known chats, waiting updates
data/accounts.key     the key to them (secret!)
data/userbot_api.log  log, older ones end in .1, .2 and so on
source/setup          builds the program, `bash source/setup test` runs all tests
source/src/engine     connections, encryption, key exchange
source/src/system.rs  what is different on Linux, macOS and Windows
source/src/schema     Telegram's types to JSON and back
source/src/files      file ids, uploads, downloads, other data centers
source/src/accounts   accounts, logins, known chats
source/src/updates    order of the updates, gaps, getUpdates, webhook, filters and actions of the handlers
source/src/methods    the methods, text formatting, messages
source/src/config.rs  the settings and their usual values
source/src/limits.rs  what an account may use
source/src/admin.rs   the admin methods
source/src/http.rs    the HTTP server
source/src/pipe.rs    the mode without a server
source/src/web.rs     links and webhooks, http and https
source/src/store.rs   the databases
source/src/safe.rs    their encryption
source/src/pack.rs    their compression
source/raw_docs.py    makes the pages of the raw methods from `api.tl`, GitHub runs it for this site
source/bench          compares the speed with Python libraries, GitHub runs it for this site
source/schema         `api.tl`, the list of Telegram's types, `methods.txt`, the descriptions of the raw methods,
                      and `pack.words`, common pieces of updates for the compression.
                      Never change `pack.words`: stored updates could no longer be read
```

## Databases

Every account has its own file. Damage to one does not touch the others: what is still readable is moved to a new file, the old one stays as `….db.damaged`.

The files alone are useless without `data/accounts.key`. Whoever can read the whole `data` folder can use the accounts. If the key is lost, every account must log in again, so back up the key together with the folder.

## Tests

```bash
bash source/setup test
```

They run in a closed network against a fake Telegram and never touch real accounts. Every answer in them is compared with the [types](types.md): a field that is not explained there, or is missing, is an error.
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

grammers itself is licensed under MIT or Apache 2.0, at your choice. The copy of its licence is in `source/schema/LICENSE-MIT`.
