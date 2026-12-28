---
title: Updates
description: Receive messages with getUpdates or a webhook
nav_order: 7
---

# Updates

| Kind | When |
|---|---|
| `message`, `edited_message`, `channel_post`, `edited_channel_post` | always, unless `allowed_updates` says otherwise |
| `deleted_messages` | on request: `message_ids`, and `chat` for channels and supergroups |
| `poll` | on request: new votes in a poll this account has seen |
| `message_reaction_count` | on request: the reactions to a message changed |
| `raw` | on request: everything as Telegram sends it |

Differences from the Bot API:

* Messages the account sends from other devices are reported with `"outgoing":true`, except in Saved Messages, where Telegram does not mark them. Messages sent through this API are not reported.
* `media_type` names the kind of media, also for kinds this API has no details for.
* `service_type` names the kind of a service message.
* `reply_to_message` is complete if the message was seen since the start, otherwise it has only `message_id`, `chat` and `date: 0`.

If Telegram refuses to hand out missed messages for a while ("flood wait"), new messages still come at once. The missed ones follow as soon as Telegram allows it, so in that case older messages can arrive after newer ones.

Updates are kept until a `getUpdates` with a higher `offset` confirms them or the webhook has taken them. The usual limits are those of the Bot API server: 24 hours, 100,000 updates and 128 MB per account, see [Settings](settings.md). If the queue is full, the waiting updates stay and new ones are dropped until there is room; the log then says so every hour. `getWebhookInfo` shows in `pending_update_count` how many are waiting.

## Webhook

```bash
curl -s localhost:8090/user<token>/setWebhook -d url=http://127.0.0.1:9000/updates
```

* Every update is a POST with JSON. Any 2xx answer takes it.
* Updates of one chat arrive in order, one after the other. Different chats are sent at the same time.
* An error is repeated after 1 second, then more and more slowly, at most every 60 seconds, or when `Retry-After` says so. Other chats go on.
* If the address cannot be reached, it is tried at least every 5 seconds. Updates wait up to 24 hours, within the limits above.
* After a crash an update may come a second time, with the same `update_id`.
* The answer may contain a method: `{"method":"sendMessage","chat_id":…,"text":…}`
* The webhook survives restarts. While it is set, `getUpdates` answers 409.
