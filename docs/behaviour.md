---
title: What it takes care of
description: Outages, missed updates and the limits of user accounts
nav_order: 11
---

# What it takes care of

* Lost connections, outages, wrong clocks and changed servers: it connects again by itself. The first tries follow within a second. The longer an outage lasts, the longer the breaks between them: a tenth of the time that has passed, 8 seconds at most, or 2 seconds while a request is waiting.
* An account is never used over IPv4 and IPv6 at the same time, because Telegram cancels such a login for good. If one of the two is dead, all connections change to the other one after about 45 seconds.
* Missed updates: every gap in Telegram's numbering is noticed and fetched, also after a restart or a crash.
* No update is lost in a crash. The server stores every update before it hands it out. [Without a server](pipe.md) it hands them out at once and stores them at the same time, what was not stored yet comes again from Telegram.
* Uploads and downloads go on after a lost connection. They have their own connections, so messages do not wait for them.
* An expired `file_id` is renewed through the message, profile or sticker set it came from.
* Names: if a message mentions people or channels this account does not know yet, their names are fetched before the message is reported.
* A message is not sent twice if the connection breaks while sending: Telegram recognises the repeat by its number.
* A login Telegram refuses is tried again after 2 seconds, then every 30 seconds over a single connection. Until it works again:
  * the log says so every 10 minutes, with the command to log in again
  * methods answer 401
  * `getUpdates` still hands out the waiting updates, then answers 503, so a program that repeats after errors goes on by itself after the new login

## Limits

* Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots.
* An account can write to chats in its list, to people it has already exchanged messages with, and to anyone with a `@username`.
  People and channels that only showed up in a shared chat or in a forwarded message can be used by their number until the next start. The bare number of any other stranger gives "chat not found".
* User accounts cannot send buttons (`reply_markup`).
* After a very long break Telegram itself skips part of the missed updates. The log then says so.
* If Telegram's answer is lost for a raw method without `random_id`, the error says that it is unknown whether the request was carried out.
