---
title: Start the server
description: Install the server, log in and send the first message
nav_order: 2
---

# Start the server

{: .note }
You only need a server if several programs or computers share the accounts, or for a Bot API library. For Python and JavaScript there are [packages](python.md), and every other language can [use the program directly](pipe.md).

You need Linux. Everything else is fetched by the setup, on Debian and Ubuntu also the compiler and `git` (as root).

## 1. Get the program

```bash
git clone https://github.com/Surendra9123/telegram-userbot-api.git
cd telegram-userbot-api
bash start
```

The first start builds the program, which takes about 2 minutes, and creates `data/.env` with every setting explained in it.

## 2. Fill in API_ID and API_HASH

Get both from [my.telegram.org](https://my.telegram.org) under "API development tools" and write them into `data/.env`:

```text
API_ID=12345
API_HASH=0123456789abcdef0123456789abcdef
```

Then start it again:

```bash
bash start
```

It listens on `http://127.0.0.1:8090` and can only be reached from this computer, until you [open it to others](public.md).

## 3. Log in

In a second terminal, in the same folder:

```bash
bash login
```

It asks for phone number, code and password, and shows the account's token at the end. More ways are under [Log in](login.md).

{: .warning }
A token gives full control of the account. Keep it like a password.

## 4. Send a message

`me` is the chat with yourself, "Saved Messages":

```bash
curl http://127.0.0.1:8090/user<token>/sendMessage -d chat_id=me -d text=Hello
```

Go on with [Requests](requests.md) or with the [examples](examples.md).

## Keep it running

`start` starts the program again if it ever stops by itself. Ctrl+C ends it. To start it together with the computer, make it a service in `/etc/systemd/system/userbot-api.service`, with the folder you use:

```ini
[Unit]
Description=Telegram Userbot API
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/bin/bash /opt/telegram-userbot-api/start
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
systemctl daemon-reload
systemctl enable --now userbot-api
```

## Without building

The [releases](https://github.com/Surendra9123/telegram-userbot-api/releases) contain the finished program for Linux, Windows and macOS as `userbot_api-….tar.gz` or `.zip`. Unpack it, rename `.env.example` to `.env`, fill in `API_ID` and `API_HASH`, and start `userbot_api` in that folder. Logins and the log are kept there too. Log in as described under [Log in](login.md).

## Update

```bash
git pull
bash source/setup build
```

The new version is in use after a restart. Accounts, tokens and waiting updates stay.
