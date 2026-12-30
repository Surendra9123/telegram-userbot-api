---
title: Examples
about: Complete programs to copy, from the first commands to a bot with payments.
for: packages
---

Each of these is a complete program. They are in the folder [examples](repo:examples/), and every one is tested with each new version.

## Commands for your own account

It answers `.ping`, saves messages with `.save`, tells with `.who` who is in a chat, and keeps photos that others send you.

::: python
```include examples/python/easy.py
```
:::

::: javascript
```include examples/javascript/easy.mjs
```
:::

## Reactions, questions and actions

It tells you when somebody reacts to one of your messages, watches chats, asks questions, and prints deleted messages and new logins.

::: python
```include examples/python/handlers.py
```
:::

::: javascript
```include examples/javascript/handlers.mjs
```
:::

## A bot with buttons and payment

It needs the token of a bot from [@BotFather](https://t.me/BotFather) in the variable `BOT_TOKEN`, and `API_ID` and `API_HASH`.

::: python
```include examples/python/buttons.py
```

## A bot written for Pyrogram

Only its import is another one, see [Pyrogram and Kurigram](guide:pyrogram).

```include examples/python/pyrogram_bot.py
```
:::

::: javascript
```include examples/javascript/buttons.mjs
```
:::
