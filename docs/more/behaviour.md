---
title: What it takes care of
about: Outages, missed updates, expired files and refused logins, without anything from you.
---

* **Connections.** After lost connections, outages, wrong clocks and changed servers it connects again by itself. The first tries follow within a second. The longer an outage lasts, the longer the breaks between them: a tenth of the time that has passed, 8 seconds at most, or 2 seconds while a request is waiting.
* **One network.** An account is never used over IPv4 and IPv6 at the same time, because Telegram cancels such a login for good. If one of the two is dead, all connections change to the other one after about 45 seconds.
* **Missed updates.** Every gap in Telegram's numbering is noticed and fetched, also after a restart or a crash.
* **Crashes.** No update is lost. The HTTP server stores every update before it hands it out. Without a server the program hands them out at once and stores them at the same time, and what was not stored yet comes again from Telegram.
* **Files.** Uploads and downloads go on after a lost connection. They have their own connections, so messages do not wait for them. An expired `file_id` is renewed through the message, profile or sticker set it came from.
* **Names.** If a message mentions people or channels this account does not know yet, their names are fetched before the message is reported.
* **Nothing twice.** A message is not sent twice if the connection breaks while sending. Telegram recognises the repeat by its number.

## When Telegram refuses the login

It is tried again after 2 seconds, then every 30 seconds over a single connection. Until it works again:

* The [log](guide:logs) says so every 10 minutes, with the command to log in again.
* Methods answer with error 401.
* Waiting updates are still handed out.

::: languages
After the waiting updates {getUpdates} answers 503, so a program that repeats after errors goes on by itself after the new login.
:::

If Telegram's answer is lost for a [method of Telegram itself](raw:) without `random_id`, the error says that it is unknown whether the request was carried out.
