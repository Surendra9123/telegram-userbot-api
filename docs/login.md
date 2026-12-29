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
* `session=…` with a session string from Pyrogram, Kurigram or Telethon. The program the session came from should no longer use it.

With any of them: `proxy=…` and `transport=…` for this account only, see [Proxies](proxies.md), and `test_mode=true` for Telegram's test servers.

A login that is not finished expires after 10 minutes. An account that logs in again keeps its token and its waiting updates, and gets what it missed. No restart is needed.

{: .warning }
A token gives full control of the account. Keep it like a password.
