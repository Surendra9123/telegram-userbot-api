---
title: Inside
about: Folders, databases, connections, tests and licence, for everybody who wants to change the program.
---

## Files

| Where | What is there |
|---|---|
| `start` | Starts the server. |
| `login` | Logs an account in, or in again. |
| `docs/` | The guides of this documentation, by part. |
| `examples/` | Programs in many languages that use the API. |
| `packages/` | The Python and the JavaScript package, with the layer for Pyrogram programs in `python/telegram_userbot_api/compat`: `methods.txt` lists the methods with their parameters, `types.txt` every type they answer with, `words.txt` what they mean, `samples.txt` the values in the examples, `client.txt` the client, its filters and handlers. `build.py` makes the code for both packages from them. |
| `.env.example` | Every setting with its usual value, for a new `data/.env`. |
| `data/.env` | The settings. `start` creates it. |
| `data/accounts/` | One encrypted database per account: login, known chats, waiting updates. |
| `data/accounts.key` | The key to them. Keep it secret. |
| `data/userbot_api.log` | The log. Older ones end in `.1`, `.2` and so on. |
| `source/setup` | Builds the program. `bash source/setup test` runs all tests. |
| `source/src/main.rs` | Start and end of the program. |
| `source/src/config.rs` | The settings and their usual values. |
| `source/src/constants` | Fixed values in one place: limits, waits, formats, names of Telegram, texts. |
| `source/src/server` | The ways to reach it: http, pipe, terminal (login and call), and the admin methods. |
| `source/src/methods` | Every method, one folder per subject: messages, chats, account, bots, stickers, money, and `table.rs`, the simple ones as one line each. |
| `source/src/shapes` | Telegram's objects to those of the Bot API: messages, files, buttons, gifts, rich messages. |
| `source/src/text` | HTML, Markdown and their entities. |
| `source/src/updates` | Order of the updates, gaps, getUpdates, webhook, filters and actions of the handlers. |
| `source/src/accounts` | Accounts, logins, known chats, limits. |
| `source/src/files` | File ids, uploads, downloads, other data centers. |
| `source/src/schema` | Telegram's types to JSON and back. |
| `source/src/engine` | Sessions, key exchange, encryption. |
| `source/src/engine/network` | Addresses of Telegram, connections, their transports and disguises, proxies. |
| `source/src/storage` | The databases, their encryption and compression. |
| `source/src/utils` | Time and random numbers, log, web links, what is different on Linux, macOS and Windows. |
| `source/docs` | Makes this documentation from the guides, the lists in `packages` and the code. |
| `source/bench` | Compares the speed with Python libraries. GitHub runs it for this documentation. |
| `source/schema` | `api.tl`, the list of Telegram's types, `methods.txt`, the descriptions of its methods, and `pack.words`, common pieces of updates for the compression. Never change `pack.words`: stored updates could no longer be read. |
| `source/grammers` | The parts of [grammers](https://codeberg.org/Lonami/grammers) this program is built with. |

## Databases

Every account has its own file. Damage to one does not touch the others: what is still readable is moved to a new file, the old one stays as `….db.damaged`.

The files alone are useless without `accounts.key` beside them. Whoever can read the whole folder can use the accounts. If the key is lost, every account must log in again, so back up the key together with the folder.

## Connections

* The addresses of Telegram's data centers are asked from Telegram, kept in the database and asked again when they are too old.
* If the first address does not answer at once, the next one is tried next to it, over IPv4 and IPv6. The first one that answers is used.
* All connections of one login use the same network and the same proxy. Telegram ends logins that come from two places at once.
* A connection that stays silent is noticed by its missing pings and replaced. What was not answered is sent again under the same number, so nothing is done twice.
* Files have four connections of their own. They are opened for the first file and closed after a minute without one.
* A quiet account costs almost nothing: the program sleeps until something arrives or is due. In the minute after something happened it pings every second, later every 5 seconds.
* Packets that are too old, repeated, or for another session are refused.
* With a [proxy](guide:proxies) nothing ever goes around it.

## This documentation

The pages of the methods, types and handlers are made from the same lists as the packages, for every language. When a new method has no description, an example does not fit or a link leads nowhere, nothing is made, and the reason is shown:

```bash
bash source/setup docs
```

The finished pages are then in `source/tools/site`. When a change arrives in the branch `main`, GitHub makes and publishes them by itself.

## Tests

```bash
bash source/setup test
```

They run in a closed network against a fake Telegram and never touch real accounts. Every answer in them is compared with the [types](page:types): a field that is not explained there, or is missing, is an error. Two of the tests call every single method, as a user and as a bot, with answers of every kind. The examples are tested along with it, as far as their languages are installed on the computer.

## Licence

The project is under the [MIT License](repo:LICENSE).

Thanks to [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust this project builds on. From it come:

* the list of all types and methods of Telegram, `source/schema/api.tl`
* `grammers-tl-types`, the messages of the MTProto protocol itself
* `grammers-tl-parser`, which reads the list, so that every method can be called by its name

How connections, sessions and logins behave in unusual cases was learned from [TDLib](https://github.com/tdlib/td), Telegram's own library. The names of the layer for Pyrogram programs are those of [Kurigram](https://github.com/kurigram-org/kurigram). No code comes from either of them.

grammers itself is licensed under MIT or Apache 2.0, at your choice. Its parts and its licence are in `source/grammers`, so the build needs nothing from its website.
