---
title: Updates
about: Every kind of update, what is in it, and how to get it.
for: languages
---

An {Update} has an `update_id` and one more field, named after its kind:

```json
{
  "update_id": 512346,
  "messages_read": {
    "chat": {"id": 1234567, "type": "private", "first_name": "Anna"},
    "message_id": 42,
    "outgoing": true
  }
}
```

User accounts get new and changed messages without asking. Name everything else in `allowed_updates` of {getUpdates} or {setWebhook}, or in a [handler](guide:handlers). Bots get what they get from the Bot API.

```made updates
```

## What Telegram does not tell

Telegram does not tell user accounts everything it tells bots:

* {on message_reaction} comes for reactions to messages of this account, as far as Telegram names the people. For all other messages there is {on message_reaction_count}.
* {on chat_join_request} comes to administrators who may invite people. Several requests in a short time can come together, `pending_count` says how many are open.
* Interruptions of less than about a second are not reported as {on connection}.

## Differences from the Bot API

* Messages the account sends from other devices are reported with `"outgoing": true`, except in Saved Messages, where Telegram does not mark them. Messages sent through this API are not reported.
* `media_type` names the kind of media, also for kinds this API has no details for.
* `service_type` names the kind of a service message.
* `reply_to_message` is complete if the message was seen since the start. Otherwise it has only `message_id`, `chat` and `"date": 0`.
* `edit_hidden` marks an edit that Telegram's apps do not show as one, such as most edits by bots.
* A reaction or a new number of views is no `edited_message`, although Telegram sends both in the same way as an edit. To tell them apart, the program compares the message with what it was before. It remembers the last 10,000 messages of each account until it is stopped.
* `edit_unconfirmed` marks an `edited_message` that could not be compared, because the message is older than that. Something else than its content may have changed. This happens with posts in channels and with messages of other bots, not with those of people.

## Missed and waiting updates

If Telegram refuses to hand out missed messages for a while ("flood wait"), new messages still come at once. The missed ones follow as soon as Telegram allows it, so in that case older messages can arrive after newer ones.

Updates are kept until a {getUpdates} with a higher `offset` confirms them or the webhook has taken them. The usual limits are those of the Bot API server: 24 hours, 100,000 updates and 128 MB per account, see [Settings](guide:settings). If the queue is full, the waiting updates stay and new ones are dropped until there is room. The log then says so every hour. {getWebhookInfo} shows in `pending_update_count` how many are waiting.
