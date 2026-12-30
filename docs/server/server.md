---
title: Start the server
about: Install the HTTP server, log in, and keep it running.
for: languages
---

::: note
You only need a server if several programs or computers share the accounts, or for a Bot API library. Every language can also [use the program directly](guide:home).
:::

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

```ini
API_ID=12345
API_HASH=0123456789abcdef0123456789abcdef
```

Then run `bash start` again. The server listens on `http://127.0.0.1:8090` and can only be reached from this computer, until you [open it to others](guide:public).

## 3. Log in

In a second terminal, in the same folder:

```bash
bash login
```

It asks for phone number, code and password, and shows the account's token at the end. More ways are under [Log in](guide:login).

::: warning
A token gives full control of the account. Keep it like a password.
:::

## 4. Send a message

```bash
read -rsp "Token: " TOKEN
curl -s "http://127.0.0.1:8090/user$TOKEN/sendMessage" -d chat_id=me -d text=Hello
```

Go on with [HTTP requests](guide:http).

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

Take the finished program for Linux, Windows or macOS as under [Command line](guide:shell#get-the-program). Rename `.env.example` to `.env`, fill in `API_ID` and `API_HASH`, and start `userbot_api` in that folder. Logins and the log are kept there too.

## Update

```bash
git pull
bash source/setup build
```

The new version is in use after a restart. Accounts, tokens and waiting updates stay.
