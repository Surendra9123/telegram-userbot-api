---
title: Updates
description: Receive messages with getUpdates or a webhook
nav_order: 8
---

# Updates

| Kind | When |
|---|---|
| `message`, `edited_message`, `channel_post`, `edited_channel_post` | always, unless `allowed_updates` says otherwise |
| `deleted_messages` | on request: `message_ids`, and `chat` for channels and supergroups |
| `album` | on request: messages sent together as one group, once for all of them. The messages also come one by one |
| `message_reaction` | on request: somebody reacted to a message of this account |
| `message_reaction_count` | on request: the reactions to a message changed |
| `message_views` | on request: a post was seen or forwarded more often |
| `messages_read` | on request: messages were read, up to this one |
| `pinned_messages` | on request: messages were pinned or unpinned |
| `poll` | on request: new votes in a poll this account has seen |
| `story` | on request: a new, changed or deleted story |
| `chat_action` | on request: somebody is typing, recording, sending a file, … |
| `chat_join_request` | on request: somebody wants to join a chat this account manages |
| `chat_updated` | on request: this account joined or left a chat, or its rights or the chat changed |
| `draft_message` | on request: a draft was changed on another device |
| `user_status` | on request: somebody came online or went offline |
| `user_updated` | on request: somebody changed name, username, phone number or emoji status |
| `user_blocked` | on request: this account blocked or unblocked somebody |
| `call` | on request: a phone call rings, was accepted or has ended |
| `video_chat` | on request: a video chat started, changed or ended |
| `new_login` | on request: somebody logged in to this account |
| `connection` | on request: the connection to Telegram was lost or is there again, `is_connected` |
| `raw` | on request: everything as Telegram sends it |

"On request" means: name it in `allowed_updates` of `getUpdates` or `setWebhook`. In the packages for Python and JavaScript, a [handler](handlers.md) for it is enough.

## What is in them

Everybody mentioned is a complete `user` or `chat` as in the Bot API. A question mark means: only if there is something to say.

| Kind | Fields |
|---|---|
| `album` | `message_id`, `message_ids`, `messages`, `media_group_id`, `chat`, `from`?, `sender_chat`?, `date`, `caption`?, `caption_entities`?, `outgoing`?, `forward_origin`?, `reply_to_message`?, `message_thread_id`? |
| `message_reaction` | `chat`, `message_id`, `user` or `actor_chat`, `date`, `old_reaction` (always empty), `new_reaction` |
| `message_reaction_count` | `chat`, `message_id`, `date`, `reactions` |
| `message_views` | `chat`, `message_id`, `views`?, `forwards`? |
| `messages_read` | `chat`, `message_id`, `outgoing`: the other side has read them, `unread_count`?, `message_thread_id`? |
| `pinned_messages` | `chat`, `message_ids`, `is_pinned` |
| `story` | `story_id`, `chat`, `date`, `expire_date`, `media_type`, `photo` or `video`, `caption`?, `views`?, `is_deleted`?, `is_skipped`? (ask `getStories` for it), … |
| `chat_action` | `chat`, `action` as in `sendChatAction`, also `cancel`, `from` or `sender_chat`, `progress`?, `message_thread_id`? |
| `chat_join_request` | `chat`, `from`, `user_chat_id`, `date`, `pending_count` |
| `chat_updated` | `chat`, `date`, `status`?: `creator`, `administrator`, `member`, `restricted`, `left`, `kicked`, `deactivated` |
| `draft_message` | `chat`, `text` (empty: deleted), `entities`?, `date`, `message_thread_id`? |
| `user_status` | `user`, `status`: `online`, `offline`, `recently`, `last_week`, `last_month`, `long_ago`; `last_online_date`?, `next_offline_date`? |
| `user_updated` | `user`, `date`, `changed`: `name`, `phone_number`, `emoji_status`, `other`; `phone_number`?, `emoji_status_custom_emoji_id`? |
| `user_blocked` | `user` or `chat`, `is_blocked`, `is_blocked_for_stories` |
| `call` | `call_id`, `state`: `ringing`, `accepted`, `active`, `ended`; `user`, `outgoing`, `is_video`, `date`, at the end `reason` and `duration` |
| `video_chat` | `chat`, `video_chat_id`, `is_active`, `title`?, `member_count`?, `start_date`?, `duration`? |
| `new_login` | `session_id`, `is_unconfirmed`, `date`?, `device`?, `location`? |

Telegram does not tell user accounts everything it tells bots:

* `message_reaction` comes for reactions to messages of this account, as far as Telegram names the people. For all other messages there is `message_reaction_count`.
* `chat_join_request` comes to administrators who may invite people. Several requests in a short time can come together, `pending_count` says how many are open.
* Interruptions of less than about a second are not reported as `connection`.

## Differences from the Bot API

* Messages the account sends from other devices are reported with `"outgoing":true`, except in Saved Messages, where Telegram does not mark them. Messages sent through this API are not reported.
* `media_type` names the kind of media, also for kinds this API has no details for.
* `service_type` names the kind of a service message.
* `reply_to_message` is complete if the message was seen since the start, otherwise it has only `message_id`, `chat` and `date: 0`.

## Missed and waiting updates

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
