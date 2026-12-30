---
title: Log in
description: Log an account in with phone number, QR code, an existing session or the token of a bot
nav_order: 3
---

# Log in

The easy way asks for phone number, code and password, or for the token of a bot. The program must be running:

```bash
bash login
```

## From your own program

Every step is a request to `/login`. The answer says in `state` what comes next.

```bash
curl -s localhost:8090/login -d phone_number=+15551234567
{"ok":true,"result":{"login":"Xy…","state":"code","sent_by":"app","length":5}}

curl -s localhost:8090/login -d login=Xy… -d code=12345
{"ok":true,"result":{"login":"Xy…","state":"ready","token":"1001:AbC…","user":{…}}}
```

| `state` | What to send, always with `login=…` |
|---|---|
| `code` | `code=…`, or `resend=true` for another way of sending it |
| `password` | `password=…` (the account has two-step verification) |
| `qr` | nothing: show `url` as a QR code and scan it in Telegram under Settings > Devices. `timeout=20` waits for the scan. `url` changes every 30 seconds |
| `ready` | done, keep the `token` |

## Other ways to begin

* `bot_token=…` logs in a [bot](bots.md), the answer is `ready` at once
* `qr=true` instead of a phone number
* `session=…` with a session string of a user or a bot, from here, Pyrogram, Kurigram or Telethon. The answer is `ready` at once. The program it came from must no longer use it, see [below](#take-a-login-with-you).

With any of them: `proxy=…` and `transport=…` for this account only, see [Proxies](proxies.md), and `test_mode=true` for Telegram's test servers.

A login that is not finished expires after 10 minutes. An account that logs in again keeps its token and its waiting updates, and gets what it missed. No restart is needed.

## Take a login with you

`exportSessionString` gives the login of a user or a bot as one line of text. Whoever logs in with it needs no code, no password and no bot token.

```bash
curl -s localhost:8090/user1001:AbC…/exportSessionString -d remove=true
{"ok":true,"result":"AgAB…"}

curl -s other-server:8090/login -d session=AgAB…
{"ok":true,"result":{"login":"","state":"ready","token":"1001:XyZ…","user":{…}}}
```

In Python it is `app.export_session_string()` and `Client("my_account", session_string="AgAB…")`, in JavaScript `app.exportSessionString()` and `new Client("my_account", { sessionString: "AgAB…" })`. Pyrogram and Kurigram read the same string.

With `remove=true` the account leaves this program and stays logged in at Telegram: that is the way to move it. Without it, the string is a copy for a safe place.

{: .warning }
Never use one login in two places at the same time. Telegram may end it for both, and the account has to log in again.

`SESSION_STRINGS=no` in the [settings](settings.md) turns the export off.

{: .warning }
A token or a session string gives full control of the account. Keep it like a password.
