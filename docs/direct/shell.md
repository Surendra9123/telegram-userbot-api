---
title: Command line
about: Get the program, log in, and call methods from the shell.
for: languages
---

## Get the program

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
```

| Computer | File |
|---|---|
| Linux | [userbot_api-linux-x64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz) |
| Linux with ARM | [userbot_api-linux-arm64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-arm64.tar.gz) |
| macOS | [userbot_api-darwin-arm64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-darwin-arm64.tar.gz) |
| macOS with Intel | [userbot_api-darwin-x64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-darwin-x64.tar.gz) |
| Windows | [userbot_api-win32-x64.zip](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-win32-x64.zip). The program there is `userbot_api.exe`. |

## Log in once

```bash
./userbot_api login my_data
```

It asks for `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), then for phone number, code and password. With the token of a bot it logs in the bot. `my_data` is the folder for logins, waiting updates, the [log](guide:logs) and the [settings](guide:settings) in `my_data/.env`. It is created if it is not there.

`login my_data test` logs in on Telegram's test servers.

## Call a method

```bash
./userbot_api call my_data sendMessage chat_id=me text=Hello
./userbot_api call my_data sendPhoto chat_id=me photo=file:cat.jpg caption="My cat"
./userbot_api call my_data getChatHistory chat_id=@telegram limit=3
```

It prints the result as JSON. If something goes wrong, it prints the reason as an error and ends with 1.

* Parameters with objects in them are given as JSON in one piece, such as ``'{"chat_id": "me", "text": "Hello"}'``.
* `--account 1001` in front of the method picks an account if several are logged in.
* `raw/users.getUsers` and the like call [methods of Telegram itself](raw:).

## In a script

A script that calls many methods is faster if it keeps the program running, as the [first program in Bash](guide:bash) does.
