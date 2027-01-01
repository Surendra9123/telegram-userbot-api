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

## What is not asked twice

Many small questions are the quickest way to such a break, so the library remembers answers:

* {getChat}, {getChatMember}, {getChatAdministrators}, {getChatMemberCount}, topics and sticker sets give the same answer for 10 seconds without asking Telegram. They ask again sooner if Telegram tells of a change in the chat, or if this account changes something there. Whoever is not in the chat is asked for every time.
* After this account has changed a chat or a sticker set, Telegram may still give the old answer for a few seconds. So nothing about it is remembered for the next 30 seconds. After a change by somebody else, an answer is given again for 2 seconds at most, for the next 10 seconds.
* If the same question is asked several times at the same moment, Telegram gets it once.
* A username that does not exist is not looked up again for 5 minutes.
* During a break that Telegram wants, the same question is refused at once and does not make the break longer. Sending is not affected.
* A message that was deleted before somebody answered it is not looked for again for an hour.

Raw methods always go to Telegram. `CACHE_SECONDS` in the [settings](guide:settings) changes the 10 seconds, and 0 switches this off. Write it into the file `.env` in the folder of the account: an environment variable with this name has no effect, also not in the packages and with `userbot_api pipe`.

Telegram does not tell of every change. The new bio of somebody else, for example, can show up to 10 seconds late.

Everything that is remembered has a fixed size and an age. The oldest is forgotten first, also on disk.

## Your own limits

Every account can have limits, for example how many messages it may send in a minute: `MESSAGES_PER_MINUTE` in the [settings](guide:settings). {getLimits} shows an account its limits and how much of them is in use.
