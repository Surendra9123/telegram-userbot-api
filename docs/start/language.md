---
title: %title%
menu: First program in %title%
about: Use Telegram from %title%: get the program, log in, send and receive messages.
for: languages
---

You need %needs%. Your program starts `userbot_api` and exchanges lines of JSON with it. No server has to run.

## 1. Get the program

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
```

The files for ARM, macOS and Windows are under [Command line](guide:shell#get-the-program).

## 2. Log in once

```bash
./userbot_api login my_data
```

It asks for `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), then for phone number, code and password. With the token of a bot it logs in the bot. `my_data` is the folder for the login.

## 3. Write the first program

%save%

```include %file%
```

Then start it:

```bash
%start%
```

It sends a text and a small file to your Saved Messages, and answers your own `.ping` in any chat with "pong". Ctrl+C ends it.

The upper part is a small client to keep. Below it, `call` calls every [method](page:methods) by its name:

```call
sendPhoto {"chat_id": "@friend", "photo": "cat.jpg", "caption": "My cat"}
```

## Go on

* [Call methods](guide:calls): what they take and what comes back.
* [Receive messages](guide:receiving): which kinds of updates there are.
* [All methods](page:methods) and [types](page:types), each with an example.

## With a server instead

If several programs share the accounts, start the [HTTP server](guide:server). The program for it needs %server_needs% and is started with `%server_start%`:

```include %server_file%
```
