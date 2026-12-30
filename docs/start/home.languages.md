---
title: Quick start
about: Use Telegram from every programming language, without a server.
for: languages
---

The program is one file. Your own program starts it and talks to it with lines of JSON, the way TDLib is used. Nothing has to be installed and no server has to run: no HTTP, no port, no token.

## Choose your language

```made languages
```

Choose it at the top of the page too. Then all examples of the documentation are in this language.

Any other language can do the same: start a program, write lines, read lines. How they look is under [Requests and answers](guide:protocol). For [Python](site:python/) and [JavaScript](site:javascript/) there are finished packages.

## Or an HTTP server

If several programs or computers share the accounts, the same program can run as an HTTP [server](guide:server) that works like the Bot API. Bot API libraries can use it as well.

## Try it in a minute

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
./userbot_api login my_data
./userbot_api call my_data sendMessage chat_id=me text=Hello
```

More about it is under [Command line](guide:shell).
