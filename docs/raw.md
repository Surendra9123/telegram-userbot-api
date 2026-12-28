---
title: Any other method of Telegram
description: Call every method of the Telegram API directly
parent: Methods
nav_order: 3
---

# Any other method of Telegram

```bash
curl -s localhost:8090/user<token>/raw/messages.getHistory -H 'Content-Type: application/json' -d '{"peer":"@telegram","limit":3}'
```

All 913 methods of layer 237 are there under the names from [core.telegram.org/methods](https://core.telegram.org/methods).

* Objects name their type in `_`: `{"_":"messageEntityBold","offset":0,"length":3}`
* Chats, users and channels may be a number, a `@username` or `me`
* Bytes are base64; numbers may also be sent as text
* `random_id` and `hash` are filled in, and reading methods have usual values for `limit` and `offset_…`
