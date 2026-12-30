---
title: Handlers
about: Let the program sort out updates itself, and carry out simple actions without you.
for: languages
---

A busy account gets thousands of updates your program does not care about. Say what you want, and the program sorts them out itself. This works [without a server](guide:protocol).

```json
{"id": 2, "method": "receiveUpdates", "params": {"handlers": [
  {"id": 1, "kinds": ["message"], "filter": ["and", ["not", ["mine"]], ["command", ["price"], ["/", "."]]]},
  {"id": 2, "kinds": ["message", "channel_post"], "filter": ["who", "chat", ["@news"]], "group": 1,
   "actions": [{"method": "forwardMessage", "params": {"chat_id": "me", "from_chat_id": "{chat.id}", "message_id": "{message_id}"}}]}
]}}
```

The first handler wants the command `/price` from others. The second one forwards every post of a channel to Saved Messages, without your program.

## Fields of a handler

| Field | What it says |
|---|---|
| `id` | A number above 0 of your choice. |
| `kinds` | The [kinds of updates](page:updates). |
| `filter` | Which of them. Everything if left out. |
| `group` | A number, 0 if left out. Of a group only the first handler that fits counts. The lowest group comes first. |
| `actions` | [Methods](page:methods) that are carried out at once, without your program. `{chat.id}` in their parameters is replaced by that field of the update. |

## What your program gets

An update comes only if at least one handler without actions fits. `for` says which:

```json
{"account": 1001, "for": [1, -3], "update": {"update_id": 8, "message": {"message_id": 43, "text": "/price tea"}}}
```

A number below 0 means: handler 3 probably fits, but your program has to check it. That happens with the filter `ask`, and with a few patterns and texts that programming languages see differently. If handler 3 has actions and fits, send `runHandler` with `handler` and `update`. Going through the groups is up to your program too, because its functions may want to end the round.

## Filters

| Filter | Fits |
|---|---|
| `["there", "photo"]` | The field is there. Fields in fields are written as `"chat.type"`. |
| `["in", "chat.type", "group", "supergroup"]` | The field has one of these values. |
| `["who", "from", [1001, "@name", "me"]]` | The person or chat is one of these. |
| `["mine"]` | Written by this account. |
| `["command", ["ping"], ["/", "."]]` | The text starts with such a command. |
| `["contains", ["word"]]` | The text or caption contains one of these, in small or capital letters. |
| `["regex", "^\\d+$", "i"]` | A pattern by the rules of Python, with `j` among the flags by those of JavaScript. Other flags are `i`, `m`, `s` and `u`. What the program cannot check itself, it asks. |
| `["and", …]`, `["or", …]`, `["not", …]` | Other filters together. |
| `["ask"]` | Your program has to decide. |

A new `receiveUpdates` replaces all handlers. If an action fails, a line without `id` and with `"ok": false` says so. `patience` is how many seconds an action may wait when Telegram asks for a break.
