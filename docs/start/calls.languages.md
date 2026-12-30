---
title: Call methods
about: What methods take, how chats and files are written, and what comes back.
for: languages
---

A call has the name of a [method](page:methods) and an object with its parameters:

```call
sendMessage {"chat_id": "me", "text": "Hello"}
```

```call
sendPhoto {"chat_id": "@friend", "photo": "cat.jpg", "caption": "My cat"}
```

`app` and `call` are the small client in the first program of your language. Upper and lower case make no difference in the name of a method.

## Chats and people

| Written as | Who it is |
|---|---|
| `me` | The chat with yourself, "Saved Messages". |
| `@username` | A person, a bot, a group or a channel. |
| `https://t.me/telegram` | The same as a link. |
| `1234567` | A person by number. |
| `-1001234567890` | A group or channel by number. |

An account can write to chats in its list, to people it has already exchanged messages with, and to everybody with a `@username`. [Why numbers sometimes do not work](guide:access-hashes)

## Files

A file to send is one of these:

* `file:///home/me/cat.jpg`, a file on this computer
* `https://example.com/cat.jpg`, an address on the web
* a `file_id` from a message, for a file Telegram already has

Over HTTP a file can also be [uploaded](guide:files#send).

## What comes back

```json
{
  "ok": true,
  "result": {
    "message_id": 42,
    "date": 1798416000,
    "chat": {"id": 1234567, "type": "private"},
    "text": "Hello"
  }
}
```

What `result` is depends on the method. Each method names its answer, and the [types](page:types) explain every field. The small clients give you `result` directly.

## Telegram's own methods

Everything Telegram's apps can do is a [method of Telegram itself](raw:). Write `raw/` in front of its name:

```call
raw/messages.getHistory {"peer": "@telegram", "limit": 3}
```
