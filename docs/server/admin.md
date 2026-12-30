---
title: Admin methods
about: See the accounts of a server, limit, block and remove them.
for: languages
---

With an `ADMIN_KEY` in the [settings](guide:settings), these answer under `http://127.0.0.1:8090/admin<key>/<method>`. [Without a server](guide:protocol) they are called `admin/<method>` and need no key.

| Method | Parameters | What it does |
|---|---|---|
| `getStats` | | Gives accounts, requests, waiting updates, memory and disk. |
| `getAccounts` | `offset`, `limit` (100, at most 1000) | Gives the accounts with state, waiting updates, disk use, and the number and time of requests since the start (0 if there was none). Never their tokens. |
| `getLimits` | `user_id` | Gives the limits of one account and their use. |
| `setLimits` | `user_id`, and any setting of "Every account" in small letters | Sets own limits for one account. `default` takes the general one again. |
| `blockAccount`, `unblockAccount` | `user_id` | A blocked account gets error 403, and its updates are not kept. |
| `removeAccount` | `user_id` | Logs the account out and deletes its database. |

```bash
curl -s "http://127.0.0.1:8090/admin$KEY/setLimits" -d user_id=1001 -d messages_per_minute=200 -d max_upload_mb=500
```
