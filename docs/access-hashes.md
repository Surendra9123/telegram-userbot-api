---
title: Access hashes
description: How people and channels are found and remembered
parent: Methods
nav_order: 4
---

# Access hashes

Telegram wants an access hash with every person and channel. This API looks after them: a number or a `@username` is enough everywhere, also in `raw`.

* It learns the hashes from everything Telegram sends, and stores them encrypted. They are only valid for this one account.
* A hash is kept for `KNOWN_PEOPLE_DAYS` (90) days after the person or chat was last seen in an update or used by a request.
* The date is written at most once in 24 hours for each of them, together for all of them, so the disk has little to do.
* What was forgotten is found again by its `@username`, in the list of the last 500 chats, or as soon as a message comes from there.
* A bot has no list of chats, but it may ask Telegram by number: every group and channel it is a member of works at once, also right after its login.
