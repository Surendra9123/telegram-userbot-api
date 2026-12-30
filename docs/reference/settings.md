---
title: Settings
about: Every setting with its usual value: connections, logins, limits and the log.
---

::: python
What you do not give to the [client](page:client) can be written into the file `.env` in the folder of the account, for example `my_account/.env`.
:::

::: javascript
What you do not give to the [client](page:client) can be written into the file `.env` in the folder of the account, for example `my_account/.env`.
:::

::: languages
All settings are in `.env` in the folder with the logins: `my_data/.env`, or `data/.env` for the HTTP server.
:::

Changes are in use after 2 seconds, without a restart. Only `API_ID`, `API_HASH`, `LISTEN` and `PORT` need one. If something in the file is wrong, the [log](guide:logs) says what, and the old settings stay in use. `userbot_api settings` prints a fresh file with all of them.

An account that goes over a limit gets error 429 with the time to wait, or 413 or "file is too big" for a file. {getLimits} shows an account its limits and how much of them is in use.

```made settings
```
