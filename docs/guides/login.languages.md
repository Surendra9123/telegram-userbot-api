---
title: Log in
about: Phone number, QR code, session string or the token of a bot, by hand or from your own program.
for: languages
---

The easy way asks for phone number, code and password, or for the token of a bot:

```bash
./userbot_api login my_data
```

For the [server](guide:server) it is `bash login`, while the server is running.

## From your own program

Every step is a call of `login`. The answer says in `state` what comes next. [Without a server](guide:protocol) it is a method like any other:

```json
{"id": 1, "method": "login", "params": {"phone_number": "+15551234567"}}
{"id": 1, "ok": true, "result": {"login": "Xy…", "state": "code", "sent_by": "app", "length": 5}}
```

Over HTTP it is a request to `/login`:

```bash
curl -s localhost:8090/login -d phone_number=+15551234567
curl -s localhost:8090/login -d login=Xy… -d code=12345
```

```json
{"ok": true, "result": {"login": "Xy…", "state": "ready", "token": "1001:AbC…", "user": {"id": 1001, "is_bot": false, "first_name": "Anna"}}}
```

| `state` | What to send, always with the `login` from the answer |
|---|---|
| `code` | `code`, or `resend=true` for another way of sending it. |
| `password` | `password`, because the account has two-step verification. |
| `qr` | Nothing. Show `url` as a QR code and scan it in Telegram under Settings > Devices. `timeout=20` waits for the scan. `url` changes every 30 seconds. |
| `ready` | Nothing, you are logged in. The `token` is only needed over HTTP. |

## Other ways to begin

| Parameter | What it does |
|---|---|
| `bot_token` | Logs in a [bot](guide:bots). The answer is `ready` at once. |
| `qr=true` | Shows a QR code instead of asking for a phone number. |
| `session` | Goes on with a session string of a user or a bot, from here, Pyrogram, Kurigram or Telethon. The answer is `ready` at once. |
| `proxy`, `transport` | The way to Telegram for this account only, see [Proxies](guide:proxies). |
| `test_mode=true` | Logs in on Telegram's test servers. |

A login that is not finished expires after 10 minutes. An account that logs in again keeps its token and its waiting updates, and gets what it missed. No restart is needed.

## Take a login with you

{exportSessionString} gives the login of a user or a bot as one line of text. Whoever logs in with it needs no code, no password and no bot token.

```call
exportSessionString {"remove": true}
```

With `remove` the account leaves this program and stays logged in at Telegram: that is the way to move it. Without it, the string is a copy for a safe place. Pyrogram and Kurigram read the same string. `SESSION_STRINGS=no` in the [settings](guide:settings) turns the export off.

::: warning
Never use one login in two places at the same time. Telegram may end it for both, and the account has to log in again.
:::

::: warning
A token or a session string gives full control of the account. Keep it like a password.
:::
