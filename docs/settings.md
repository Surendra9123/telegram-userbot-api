---
title: Settings
description: Every setting of data/.env with its usual value
nav_order: 9
---

# Settings

All settings are in `data/.env`. Changes are in use after 2 seconds, without a restart; only `API_ID`, `API_HASH`, `LISTEN` and `PORT` need one. If something in the file is wrong, the log says what, and the old settings stay in use. `source/bin/userbot_api settings` prints a fresh file with all of them.

The third column is the usual value if `PUBLIC=yes`. 0 means no limit, except where a minimum is named.

| Setting | Usual | `PUBLIC` | Meaning |
|---|---|---|---|
| `LISTEN` | 127.0.0.1 | 127.0.0.1 | Address to listen on, `0.0.0.0` or `::` for all. Others than this server's own need `PUBLIC=yes`. |
| `PORT` | 8090 | 8090 | Port to listen on. |
| `CONNECTIONS` | 2 | 1 | Connections to Telegram per account, 1 to 10. |
| `PROXY` | | | [Proxies](proxies.md) to Telegram, separated by spaces. |
| `TRANSPORT` | abridged | abridged | [How packets are packed](proxies.md#transports). |
| `PUBLIC` | no | | Strangers use this server, see [Open it to others](public.md). |
| `LOCAL_FILES` | yes | no | Accounts may send files of this server with `file:///path`. |
| `LOCAL_ADDRESSES` | yes | no | Webhooks and links may point to this server and its private network. |
| `ADMIN_KEY` | | | Opens the [admin methods](public.md#admin-methods), at least 20 letters and digits. |
| **Logins** | | | |
| `NEW_ACCOUNTS` | yes | yes | `no`: only accounts that are already here may log in. |
| `LOGIN_KEY` | | | If set, `/login` wants it as `key=…` when a login begins, at least 8 letters and digits. |
| `SESSION_STRINGS` | yes | no | Accounts may [take their login with them](login.md#take-a-login-with-you) with `exportSessionString`. |
| `MAX_ACCOUNTS` | 0 | 1000 | Accounts on this server. |
| `LOGINS_PER_HOUR` | 0 | 100 | Logins that may be started. |
| `LOGINS_AT_ONCE` | 20 | 100 | Unfinished logins, at least 1. |
| **Every account** | | | |
| `MAX_UPDATES` | 100000 | 10000 | Updates that wait to be collected, at least 1. |
| `MAX_UPDATES_MB` | 128 | 16 | Their size, at least 1. |
| `UPDATES_HOURS` | 24 | 24 | How long they wait, at least 1. |
| `REQUESTS_PER_SECOND` | 0 | 30 | Requests to this API. |
| `REQUESTS_AT_ONCE` | 0 | 50 | Requests, uploads and downloads that run at the same time. |
| `MESSAGES_PER_MINUTE` | 0 | 60 | Messages sent, also by raw methods and webhook answers. |
| `MAX_UPLOAD_MB` | 4000 | 50 | Biggest file to send, 1 to 4000. |
| `MAX_DOWNLOAD_MB` | 4000 | 50 | Biggest file to download, 1 to 4000. |
| `WEBHOOK_CONNECTIONS` | 1000 | 10 | Most connections to one webhook, whatever `max_connections` says, 1 to 1000. |
| `KNOWN_PEOPLE` | 30000 | 10000 | People an account remembers, at least 100. Those not seen for the longest time are forgotten first. |
| `KNOWN_PEOPLE_DAYS` | 90 | 90 | Days a person or chat is remembered after it was last seen or used, 0: never forget. See [Access hashes](access-hashes.md). |
| **Server and log** | | | |
| `HTTP_CONNECTIONS` | 0 | 2000 | Open connections to this API. |
| `ADDRESS_CONNECTIONS` | 0 | 100 | Open connections from one IP address (for IPv6 one /64 network). This server itself is not counted. |
| `MIN_FREE_DISK_MB` | 0 | 1000 | If less is free, new updates and big uploads are not stored. |
| `LOG_LEVEL` | info | notice | `debug`, `info`, `notice`, `warning` or `error`, see [Logs](logs.md). |
| `LOG_MAX_MB` | 10 | 10 | Size of `userbot_api.log` before a new one is begun, at least 1. |
| `LOG_BACKUPS` | 5 | 5 | Older logs that are kept, 0 to 100. |
| `LOG_SCREEN` | yes | yes | Show the log in the terminal too. |

An account that goes over a limit gets error 429 with `retry_after`, or 413 or "file is too big" for a file.
`getLimits` shows an account its limits and how much of them is in use.
