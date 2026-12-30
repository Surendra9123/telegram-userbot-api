---
title: Updates
description: Receive messages with getUpdates or a webhook
nav_order: 8
---

# Updates

| Kind | When | What is in it |
|---|---|---|
| `message`, `edited_message`, `channel_post`, `edited_channel_post` | Always, unless `allowed_updates` says otherwise. | [Message](types/messages.md#message) |
| `deleted_messages` | On request: messages were deleted. | [DeletedMessages](types/updates.md#deletedmessages) |
| `album` | On request: messages sent together as one group, once for all of them. The messages also come one by one. | [Album](types/updates.md#album) |
| `message_reaction` | On request: somebody reacted to a message of this account. | [MessageReaction](types/updates.md#messagereaction) |
| `message_reaction_count` | On request: the reactions to a message changed. | [MessageReactionCount](types/updates.md#messagereactioncount) |
| `message_views` | On request: a post was seen or forwarded more often. | [MessageViews](types/updates.md#messageviews) |
| `messages_read` | On request: messages were read, up to this one. | [MessagesRead](types/updates.md#messagesread) |
| `pinned_messages` | On request: messages were pinned or unpinned. | [PinnedMessages](types/updates.md#pinnedmessages) |
| `poll` | On request: new votes in a poll this account has seen. | [Poll](types/media.md#poll) |
| `story` | On request: a new, changed or deleted story. | [Story](types/stories.md#story) |
| `chat_action` | On request: somebody is typing, recording, sending a file, … | [ChatAction](types/updates.md#chataction) |
| `chat_join_request` | On request: somebody wants to join a chat this account manages. | [ChatJoinRequest](types/updates.md#chatjoinrequest) |
| `chat_updated` | On request: this account joined or left a chat, or its rights or the chat changed. | [ChatUpdated](types/updates.md#chatupdated) |
| `draft_message` | On request: a draft was changed on another device. | [DraftMessage](types/updates.md#draftmessage) |
| `user_status` | On request: somebody came online or went offline. | [UserStatus](types/updates.md#userstatus) |
| `user_updated` | On request: somebody changed name, username, phone number or emoji status. | [UserUpdated](types/updates.md#userupdated) |
| `user_blocked` | On request: this account blocked or unblocked somebody. | [UserBlocked](types/updates.md#userblocked) |
| `call` | On request: a phone call rings, was accepted or has ended. | [Call](types/updates.md#call) |
| `video_chat` | On request: a video chat started, changed or ended. | [VideoChat](types/updates.md#videochat) |
| `new_login` | On request: somebody logged in to this account. | [NewLogin](types/updates.md#newlogin) |
| `scheduled_message` | On request: a message was planned. | [Message](types/messages.md#message) |
| `deleted_scheduled_messages` | On request: planned messages were deleted or sent. | [DeletedScheduledMessages](types/updates.md#deletedscheduledmessages) |
| `star_balance` | On request: the balance of Telegram Stars changed. | [StarAmount](types/account.md#staramount) |
| `wallet` | On request: something happened in the [wallet](money.md#the-ton-wallet). | [WalletUpdate](types/wallet.md#walletupdate) |
| `gift_auction` | On request: something happened in an auction. | [GiftAuctionUpdate](types/money.md#giftauctionupdate) |
| `gift_craft_failed` | On request: a gift could not be made out of others. | [GiftCraftFailed](types/money.md#giftcraftfailed) |
| `connection` | On request: the connection to Telegram was lost or is there again. | [Connection](types/updates.md#connection) |
| `raw` | On request: everything as Telegram sends it. | object |
| `raw_update` | On request: the same, together with the users and chats that are mentioned in it. | [RawUpdate](types/updates.md#rawupdate) |

And for [bots](bots.md), as in the Bot API. They also get `poll` and `chat_join_request` without asking:

| Kind | When | What is in it |
|---|---|---|
| `callback_query` | A button was pressed. | [CallbackQuery](types/bots.md#callbackquery) |
| `inline_query` | Somebody asks in inline mode. | [InlineQuery](types/bots.md#inlinequery) |
| `chosen_inline_result` | Somebody has sent a result of the inline mode. | [ChosenInlineResult](types/bots.md#choseninlineresult) |
| `my_chat_member` | The bot was added, removed, promoted or blocked. | [ChatMemberUpdated](types/updates.md#chatmemberupdated) |
| `chat_member` | On request: the same for another member. | [ChatMemberUpdated](types/updates.md#chatmemberupdated) |
| `poll_answer` | Somebody has voted in a poll of the bot that is not anonymous, or taken the vote back. | [PollAnswer](types/media.md#pollanswer) |
| `pre_checkout_query` | Somebody wants to pay. | [PreCheckoutQuery](types/bots.md#precheckoutquery) |
| `shipping_query` | Somebody has entered an address. | [ShippingQuery](types/bots.md#shippingquery) |
| `purchased_paid_media` | Somebody has bought photos or videos. | [PurchasedPaidMedia](types/bots.md#purchasedpaidmedia) |
| `subscription` | A subscription has changed. | [BotSubscription](types/bots.md#botsubscription) |
| `chat_boost` | A chat was boosted. | [ChatBoostUpdated](types/updates.md#chatboostupdated) |
| `removed_chat_boost` | A boost has ended. | [ChatBoostRemoved](types/updates.md#chatboostremoved) |
| `business_connection` | A business account has connected the bot or ended that. | [BusinessConnection](types/business.md#businessconnection) |
| `business_message`, `edited_business_message` | A message in a chat of a business account. | [Message](types/messages.md#message) |
| `deleted_business_messages` | Messages of such a chat were deleted. | [DeletedBusinessMessages](types/business.md#deletedbusinessmessages) |
| `guest_message` | The bot was called in a chat it is not in. | [Message](types/messages.md#message) |
| `managed_bot` | A bot this bot manages was made or changed. | [ManagedBotUpdated](types/bots.md#managedbotupdated) |
| `widget_query`, `shared_widget_query` | A widget asks for data. | [WidgetQuery](types/bots.md#widgetquery) |
| `stopped_message_generation` | Somebody does not want to see the rest of a message that is being written. | [StoppedGeneration](types/bots.md#stoppedgeneration) |

"On request" means: name it in `allowed_updates` of `getUpdates` or `setWebhook`. In the packages for Python and JavaScript, a [handler](handlers.md) for it is enough.

## What is in them

An [Update](types/updates.md#update) has an `update_id` and one more field, named after its kind:

```json
{"update_id":512346,"messages_read":{"chat":{"id":1234567,"first_name":"Anna","type":"private"},"message_id":42,"outgoing":true}}
```

The last column above leads to all fields of each kind. Everybody mentioned is a complete [User](types/chats.md#user) or [Chat](types/chats.md#chat) as in the Bot API.

Telegram does not tell user accounts everything it tells bots:

* `message_reaction` comes for reactions to messages of this account, as far as Telegram names the people. For all other messages there is `message_reaction_count`.
* `chat_join_request` comes to administrators who may invite people. Several requests in a short time can come together, `pending_count` says how many are open.
* Interruptions of less than about a second are not reported as `connection`.

## Differences from the Bot API

* Messages the account sends from other devices are reported with `"outgoing":true`, except in Saved Messages, where Telegram does not mark them. Messages sent through this API are not reported.
* `media_type` names the kind of media, also for kinds this API has no details for.
* `service_type` names the kind of a service message.
* `reply_to_message` is complete if the message was seen since the start, otherwise it has only `message_id`, `chat` and `date: 0`.
* `edit_hidden` marks an edit that Telegram's apps do not show as one, such as most edits by bots.
* A reaction or a new number of views is no `edited_message`, although Telegram sends both in the same way as an edit. To tell them apart, the program compares the message with what it was before. It remembers the last 10,000 messages of each account until it is stopped.
* `edit_unconfirmed` marks an `edited_message` that could not be compared, because the message is older than that. Something else than its content may have changed. This happens with posts in channels and with messages of other bots, not with those of people.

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
