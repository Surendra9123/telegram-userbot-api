---
title: Limits
about: What Telegram does not like, what an account may not do, and limits you can set yourself.
---

::: warning
Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots.
:::

* An account can write to chats in its list, to people it has already exchanged messages with, and to anyone with a `@username`. [When a number is not enough](guide:access-hashes#when-a-number-is-not-enough)
* User accounts cannot send buttons (`reply_markup`). Bots can.
* `protect_content` has no effect for user accounts, because Telegram ignores it. {setChatProtectedContent} protects a whole chat.
* Checklists, and reactions in Saved Messages, need Telegram Premium.
* Files may have up to 2 GB, with Telegram Premium 4 GB.
* After a very long break Telegram itself skips part of the missed updates. The [log](guide:logs) then says so.

## Breaks that Telegram asks for

When an account does too much, Telegram asks for a break. {{Up to 60 seconds are waited for by itself.||Up to 60 seconds are waited for by itself.||The answer then has the number 429 and says how long in `retry_after`.}} [More about errors](guide:errors)

## Your own limits

Every account can have limits, for example how many messages it may send in a minute: `MESSAGES_PER_MINUTE` in the [settings](guide:settings). {getLimits} shows an account its limits and how much of them is in use.
