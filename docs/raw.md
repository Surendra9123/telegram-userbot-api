---
title: Any other method of Telegram
description: Call every method of the Telegram API directly, with an example for each
parent: Methods
nav_order: 3
---

# Any other method of Telegram

Everything Telegram's own apps can do is a method of the Telegram API, and all of them can be called with `raw/` in front of the name. The pages at the end explain every one, with its parameters and an example. They are made from [Telegram's list](https://github.com/Surendra9123/telegram-userbot-api/blob/main/source/schema/api.tl) and [short descriptions](https://github.com/Surendra9123/telegram-userbot-api/blob/main/source/schema/methods.txt) whenever one of them changes.

## Call one

```bash
curl -s http://127.0.0.1:8090/user$TOKEN/raw/messages.getHistory \
  -H 'Content-Type: application/json' \
  -d '{"peer":"@telegram","limit":3}'
```

In Python with the small client [userbot.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/userbot.py). The Python examples of all methods use it:

```python
from userbot import Userbot

app = Userbot()
history = app.invoke("messages.getHistory", peer="@telegram", limit=3)
print(history["messages"][0]["message"])
```

In JavaScript with [userbot.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/userbot.mjs):

```js
import { userbot } from "./userbot.mjs";

const app = userbot();
const history = await app.invoke("messages.getHistory", { peer: "@telegram", limit: 3 });
console.log(history.messages[0].message);
```

Both take the token from the variable `TOKEN`, see [Examples](examples.md).

## Parameters

* Chats, users and channels may be a number, a `@username` or `me`
* A message in a list like `"id":[42]` is just its number
* Other objects name their type in `_`: `{"_":"messageEntityBold","offset":0,"length":3}`. "Types for requests" lists them all
* Bytes are base64; numbers may also be sent as text
* `random_id` is filled in, and reading methods have usual values for `limit`, `hash` and `offset_…`
* If something is missing or wrong, error 400 says which parameter it is

The answer is Telegram's own, with the name of every object in `_`. "Types in answers" lists them all.

Requests go to the data center of the account. [Without a server](pipe.md#requests), the field `dc` sends one to another data center.

## Examples

A message with bold text. Positions are counted in UTF-16 units, so most emoji count as two:

```python
app.invoke(
    "messages.sendMessage",
    peer="me",
    message="Hello from a raw method",
    entities=[{"_": "messageEntityBold", "offset": 0, "length": 5}],
)
```

A reaction to a message:

```python
app.invoke("messages.sendReaction", peer="@username", msg_id=42, reaction=[{"_": "reactionEmoji", "emoticon": "👍"}])
```

The devices that are logged in to the account:

```python
for device in app.invoke("account.getAuthorizations")["authorizations"]:
    print(device["device_model"], device["app_name"], device["country"])
```

The stories of a channel:

```python
for story in app.invoke("stories.getPeerStories", peer="@telegram")["stories"]["stories"]:
    print(story["id"], story.get("caption", ""))
```

The photos of a chat, newest first:

```python
found = app.invoke("messages.search", peer="@telegram", filter={"_": "inputMessagesFilterPhotos"}, limit=10)
print([message["id"] for message in found["messages"]])
```

Who may see when the account was last online: only contacts.

```python
app.invoke(
    "account.setPrivacy",
    key={"_": "inputPrivacyKeyStatusTimestamp"},
    rules=[{"_": "inputPrivacyValueAllowContacts"}, {"_": "inputPrivacyValueDisallowAll"}],
)
```

[raw.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/raw.py) is a complete program: it reads the history, sends a message to Saved Messages, changes it and deletes it again.
