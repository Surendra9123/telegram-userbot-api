---
title: Access hashes
about: How people and channels are found by number, and when a number is not enough.
---

Telegram wants an access hash with every person and channel. This program looks after them: a number or a `@username` is enough everywhere, also in [Telegram's own methods](raw:).

* It learns the hashes from everything Telegram sends, and stores them encrypted. They are only valid for this one account.
* A hash is kept for 90 days after the person or chat was last seen in an update or used in a call. `KNOWN_PEOPLE_DAYS` in the [settings](guide:settings) changes that.
* The date is written at most once in 24 hours for each of them, together for all of them, so the disk has little to do.
* What was forgotten is found again by its `@username`, in the list of the last 500 chats, or as soon as a message comes from there.
* A bot has no list of chats, but it may ask Telegram by number. Every group and channel it is a member of works at once, also right after its login.

{resolvePeer} gives the number and the hash of anybody the account can reach:

```call
resolvePeer {"chat_id": "@telegram"}
```

## When a number is not enough

The bare number of a stranger gives "chat not found". People and channels that only showed up in a shared chat or in a forwarded message can be used by their number until the next start. For all others use the `@username`, or write to them once from Telegram.
