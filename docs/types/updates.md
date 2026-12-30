---
title: Updates
description: "What a program is told without asking. Which kinds there are and how to get them: [Updates](../updates.md) and [Handlers](../handlers.md): Update, RawUpdate, DeletedMessages, DeletedScheduledMessages, Album, MessageReaction, …"
parent: Types
nav_order: 15
generated: true
---

# Updates

What a program is told without asking. Which kinds there are and how to get them: [Updates](../updates.md) and [Handlers](../handlers.md). A `?` means: the field is only there if there is something to say.

* [Update](#update)
* [RawUpdate](#rawupdate)
* [DeletedMessages](#deletedmessages)
* [DeletedScheduledMessages](#deletedscheduledmessages)
* [Album](#album)
* [MessageReaction](#messagereaction)
* [MessageReactionCount](#messagereactioncount)
* [MessageViews](#messageviews)
* [MessagesRead](#messagesread)
* [PinnedMessages](#pinnedmessages)
* [ChatAction](#chataction)
* [ChatJoinRequest](#chatjoinrequest)
* [ChatUpdated](#chatupdated)
* [DraftMessage](#draftmessage)
* [UserStatus](#userstatus)
* [UserUpdated](#userupdated)
* [UserBlocked](#userblocked)
* [Call](#call)
* [VideoChat](#videochat)
* [NewLogin](#newlogin)
* [Connection](#connection)
* [ChatMemberUpdated](#chatmemberupdated)
* [ChatBoostUpdated](#chatboostupdated)
* [ChatBoostRemoved](#chatboostremoved)
* [WebhookInfo](#webhookinfo)
{: .names }

## Update

One update. Beside `update_id` it has exactly one more field, and the name of that field is the kind of the update.

| Field | Type | Meaning |
|---|---|---|
| `update_id` | number | Its number. The next one is higher by one. |
| `message`? | [Message](messages.md#message) | A new message. |
| `edited_message`? | [Message](messages.md#message) | A changed message. |
| `channel_post`? | [Message](messages.md#message) | A new post in a channel. |
| `edited_channel_post`? | [Message](messages.md#message) | A changed post in a channel. |
| `deleted_messages`? | [DeletedMessages](#deletedmessages) | Messages were deleted. |
| `album`? | [Album](#album) | Messages that were sent together. |
| `message_reaction`? | [MessageReaction](#messagereaction) | Somebody has reacted to a message of this account. |
| `message_reaction_count`? | [MessageReactionCount](#messagereactioncount) | The reactions to a message have changed. |
| `message_views`? | [MessageViews](#messageviews) | A post was seen or forwarded more often. |
| `messages_read`? | [MessagesRead](#messagesread) | Messages were read. |
| `pinned_messages`? | [PinnedMessages](#pinnedmessages) | Messages were pinned or unpinned. |
| `poll`? | [Poll](media.md#poll) | New votes in a poll. |
| `poll_answer`? | [PollAnswer](media.md#pollanswer) | Somebody has voted in a poll of this bot, or taken the vote back. |
| `story`? | [Story](stories.md#story) | A new, changed or deleted story. |
| `chat_action`? | [ChatAction](#chataction) | Somebody is typing, recording or sending a file. |
| `chat_join_request`? | [ChatJoinRequest](#chatjoinrequest) | Somebody wants to join a chat. |
| `chat_updated`? | [ChatUpdated](#chatupdated) | This account has joined or left a chat, or the chat has changed. |
| `draft_message`? | [DraftMessage](#draftmessage) | A draft was changed on another device. |
| `user_status`? | [UserStatus](#userstatus) | Somebody came online or went offline. |
| `user_updated`? | [UserUpdated](#userupdated) | Somebody has changed the profile. |
| `user_blocked`? | [UserBlocked](#userblocked) | This account has blocked or unblocked somebody. |
| `scheduled_message`? | [Message](messages.md#message) | A message was planned, see [Later](../user-methods.md#later) |
| `deleted_scheduled_messages`? | [DeletedScheduledMessages](#deletedscheduledmessages) | Planned messages were deleted or sent. |
| `star_balance`? | [StarAmount](account.md#staramount) | The balance of Telegram Stars has changed. |
| `wallet`? | [WalletUpdate](wallet.md#walletupdate) | Something has happened in the [wallet](wallet.md) |
| `gift_auction`? | [GiftAuctionUpdate](money.md#giftauctionupdate) | Something has happened in an auction. |
| `gift_craft_failed`? | [GiftCraftFailed](money.md#giftcraftfailed) | A gift could not be made out of others. |
| `call`? | [Call](#call) | A phone call. |
| `video_chat`? | [VideoChat](#videochat) | A video chat has started, changed or ended. |
| `new_login`? | [NewLogin](#newlogin) | Somebody has logged in to this account. |
| `connection`? | [Connection](#connection) | The connection to Telegram was lost or is there again. |
{: .fields }

**Only for bots**

| Field | Type | Meaning |
|---|---|---|
| `callback_query`? | [CallbackQuery](bots.md#callbackquery) | A button was pressed. |
| `inline_query`? | [InlineQuery](bots.md#inlinequery) | Somebody asks in inline mode. |
| `chosen_inline_result`? | [ChosenInlineResult](bots.md#choseninlineresult) | Somebody has sent a result of the inline mode. |
| `my_chat_member`? | [ChatMemberUpdated](#chatmemberupdated) | The bot was added, removed, promoted or blocked. |
| `chat_member`? | [ChatMemberUpdated](#chatmemberupdated) | The same for another member. The bot has to be an administrator. |
| `pre_checkout_query`? | [PreCheckoutQuery](bots.md#precheckoutquery) | Somebody wants to pay. Answer within 10 seconds. |
| `shipping_query`? | [ShippingQuery](bots.md#shippingquery) | Somebody has entered an address. |
| `purchased_paid_media`? | [PurchasedPaidMedia](bots.md#purchasedpaidmedia) | Somebody has bought photos or videos. |
| `subscription`? | [BotSubscription](bots.md#botsubscription) | A subscription has changed. |
| `chat_boost`? | [ChatBoostUpdated](#chatboostupdated) | A chat was boosted. |
| `removed_chat_boost`? | [ChatBoostRemoved](#chatboostremoved) | A boost has ended. |
| `business_connection`? | [BusinessConnection](business.md#businessconnection) | A business account has connected the bot or ended that. |
| `business_message`? | [Message](messages.md#message) | A new message in a chat of a business account. |
| `edited_business_message`? | [Message](messages.md#message) | A changed one. |
| `deleted_business_messages`? | [DeletedBusinessMessages](business.md#deletedbusinessmessages) | Messages of such a chat were deleted. |
| `guest_message`? | [Message](messages.md#message) | The bot was called in a chat it is not in. `answerGuestQuery` answers. |
| `managed_bot`? | [ManagedBotUpdated](bots.md#managedbotupdated) | A bot this bot manages was made or changed. |
| `widget_query`? | [WidgetQuery](bots.md#widgetquery) | A widget asks for data. |
| `shared_widget_query`? | [WidgetQuery](bots.md#widgetquery) | A shared widget is put into a chat. |
| `stopped_message_generation`? | [StoppedGeneration](bots.md#stoppedgeneration) | Somebody does not want to see the rest of a message that is being written. |
{: .fields }

**For everybody**

| Field | Type | Meaning |
|---|---|---|
| `raw`? | object | What Telegram has sent, unchanged. |
| `raw_update`? | [RawUpdate](#rawupdate) | The same, with the people and chats it names. |
{: .fields }

**Answer of** [`getUpdates`](../bot-methods.md#sending-files-and-updates) (a list)

```json
{
  "update_id": 512346,
  "message": {
    "message_id": 42,
    "date": 1798416000,
    "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
    "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
    "text": "Hello"
  }
}
```

## RawUpdate

What Telegram has sent, unchanged.

| Field | Type | Meaning |
|---|---|---|
| `update` | object | The update. |
| `users` | list of object | The people it names, as far as Telegram has described them. |
| `chats` | list of object | The same for groups and channels. |
{: .fields }

## DeletedMessages

Messages were deleted.

| Field | Type | Meaning |
|---|---|---|
| `message_ids` | list of numbers | Their numbers. |
| `chat`? | [Chat](chats.md#chat) | Where they were. Telegram only says that for channels and supergroups. |
| `ephemeral_message_ids`? | list of numbers | Numbers of messages only one person has seen. |
{: .fields }

**Update** `deleted_messages`

```json
{
  "message_ids": [42],
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}
}
```

## DeletedScheduledMessages

Planned messages were deleted or sent.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_ids` | list of numbers | Their numbers among the planned messages. |
| `sent_message_ids`? | list of numbers | Their new numbers, if they were sent. |
{: .fields }

**Update** `deleted_scheduled_messages`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_ids": [42]
}
```

## Album

Photos or files that were sent together, once for all of them.

| Field | Type | Meaning |
|---|---|---|
| `media_group_id` | text | The number they have in common. |
| `messages` | list of [Message](messages.md#message) | The messages. |
| `message_ids` | list of numbers | Their numbers. |
| `message_id` | number | Number of the first one. |
| `date` | number | When it was sent. |
| `chat` | [Chat](chats.md#chat) | Where it is. |
| `from`? | [User](chats.md#user) | The sender. |
| `sender_chat`? | [Chat](chats.md#chat) | The sender, if it was written in the name of a channel or a group. |
| `outgoing`? | true or false | It is from this account. |
| `caption`? | text | The text under it. |
| `caption_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in the text. |
| `forward_origin`? | [Origin](messages.md#origin) | Where it was forwarded from. |
| `reply_to_message`? | [Message](messages.md#message) | The message it answers. |
| `message_thread_id`? | number | The topic or thread it belongs to. |
{: .fields }

**Update** `album`

```json
{
  "media_group_id": "13874652839182736",
  "messages": [
    {"message_id": 42, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "media_group_id": "13874652839182736", "media_type": "photo", "caption": "Good morning"},
    {"message_id": 43, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "media_group_id": "13874652839182736", "media_type": "photo"}
  ],
  "message_ids": [42, 43],
  "message_id": 42,
  "date": 1798416000,
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "caption": "Good morning"
}
```

## MessageReaction

Somebody has reacted to a message of this account.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_id` | number | To which message. |
| `date` | number | When. |
| `user`? | [User](chats.md#user) | Who, if it was a person. |
| `actor_chat`? | [Chat](chats.md#chat) | Who, if it was a channel. |
| `old_reaction` | list of [ReactionType](messages.md#reactiontype) | The reactions before. Always empty for a person, Telegram only says it to bots. |
| `new_reaction` | list of [ReactionType](messages.md#reactiontype) | The reactions. |
{: .fields }

**Update** `message_reaction`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_id": 42,
  "date": 1798416000,
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "old_reaction": [],
  "new_reaction": [{"type": "emoji", "emoji": "👍"}]
}
```

## MessageReactionCount

The reactions to a message have changed.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_id` | number | The message. |
| `date` | number | When. |
| `reactions` | list of [ReactionCount](messages.md#reactioncount) | All reactions it has now. |
{: .fields }

**Update** `message_reaction_count`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_id": 42,
  "date": 1798416000,
  "reactions": [{"type": {"type": "emoji", "emoji": "👍"}, "total_count": 128}]
}
```

## MessageViews

A post was seen or forwarded more often.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_id` | number | The post. |
| `views`? | number | How often it was seen. |
| `forwards`? | number | How often it was forwarded. |
{: .fields }

**Update** `message_views`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_id": 42,
  "views": 1520
}
```

## MessagesRead

Messages were read.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_id` | number | Everything up to this message. |
| `outgoing` | true or false | `true`: the others have read messages of this account. `false`: this account has read theirs, on another device. |
| `unread_count`? | number | How many are still not read. |
| `message_thread_id`? | number | In which topic or thread. |
{: .fields }

**Update** `messages_read`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_id": 42,
  "outgoing": true
}
```

## PinnedMessages

Messages were pinned or unpinned.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_ids` | list of numbers | Which. |
| `is_pinned` | true or false | `false`: they were unpinned. |
{: .fields }

**Update** `pinned_messages`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_ids": [42],
  "is_pinned": true
}
```

## ChatAction

Somebody is doing something in a chat right now.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `action` | text | `typing`, `upload_photo`, `record_voice`, … as in `sendChatAction`, and `cancel`. |
| `from`? | [User](chats.md#user) | Who. |
| `sender_chat`? | [Chat](chats.md#chat) | Who, if it is a channel. |
| `progress`? | number | How much is uploaded, in percent. |
| `message_thread_id`? | number | In which topic. |
{: .fields }

**Update** `chat_action`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "action": "typing",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"}
}
```

## ChatJoinRequest

Somebody wants to join a chat.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Which chat. |
| `from` | [User](chats.md#user) | Who. |
| `user_chat_id` | number | Write to them with this `chat_id`. |
| `date` | number | When. |
| `pending_count`? | number | How many requests are open. Not for bots. |
| `bio`? | text | What they write about themselves. Only for bots. |
| `invite_link`? | [ChatInviteLink](members.md#chatinvitelink) | The link they have used. Only for bots. |
| `query_id`? | text | Give this to `answerChatJoinRequestQuery`. Only for bots. |
{: .fields }

**Update** `chat_join_request`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "user_chat_id": 1234567,
  "date": 1798416000
}
```

## ChatUpdated

This account has joined or left a chat, or the chat has changed.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | The chat. |
| `date` | number | When. |
| `status`? | text | What this account is there now: `creator`, `administrator`, `member`, `restricted`, `left`, `kicked` or `deactivated`. |
{: .fields }

**Update** `chat_updated`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "date": 1798416000,
  "status": "member"
}
```

## DraftMessage

A draft was changed on another device.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `text` | text | The draft, empty if it was deleted. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `date` | number | When. |
| `message_thread_id`? | number | In which topic. |
{: .fields }

**Update** `draft_message`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "text": "Hello",
  "date": 1798416000
}
```

## UserStatus

Somebody came online or went offline.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who. |
| `status` | text | `online`, `offline`, `recently`, `last_week`, `last_month` or `long_ago`. |
| `last_online_date`? | number | When they were last here, for `offline`. |
| `next_offline_date`? | number | Until when they count as online, for `online`. |
{: .fields }

**Update** `user_status`

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "status": "offline",
  "last_online_date": 1798416000
}
```

## UserUpdated

Somebody has changed the profile.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who, with the new name. |
| `date` | number | When. |
| `changed` | text | `name` (also the username), `phone_number`, `emoji_status` or `other`. |
| `phone_number`? | text | The new phone number. |
| `emoji_status_custom_emoji_id`? | text | The new emoji behind the name, empty if it was taken away. |
| `emoji_status_expiration_date`? | number | How long it stays. |
{: .fields }

**Update** `user_updated`

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "date": 1798416000,
  "changed": "name"
}
```

## UserBlocked

This account has blocked or unblocked somebody.

| Field | Type | Meaning |
|---|---|---|
| `user`? | [User](chats.md#user) | Who, if it is a person or a bot. |
| `chat`? | [Chat](chats.md#chat) | Who, if it is a channel or a group. |
| `is_blocked` | true or false | Is blocked now. |
| `is_blocked_for_stories` | true or false | Cannot see the stories of this account. |
{: .fields }

**Update** `user_blocked`

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "is_blocked": true,
  "is_blocked_for_stories": false
}
```

## Call

A phone call.

| Field | Type | Meaning |
|---|---|---|
| `call_id` | text | Its number, for `declineCall`. |
| `state` | text | `ringing`, `accepted`, `active` or `ended`. |
| `is_video` | true or false | With video. |
| `date` | number | When. |
| `user`? | [User](chats.md#user) | Who is on the other side. |
| `outgoing`? | true or false | This account is calling. |
{: .fields }

**Only when it has ended**

| Field | Type | Meaning |
|---|---|---|
| `reason`? | text | `hung_up`, `missed`, `busy`, `disconnected` or `other`. |
| `duration`? | number | How many seconds it took. |
{: .fields }

**Update** `call`

```json
{
  "call_id": "4152637485960718293",
  "state": "ringing",
  "is_video": false,
  "date": 1798416000,
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}
}
```

## VideoChat

A video chat of a group or channel.

| Field | Type | Meaning |
|---|---|---|
| `chat`? | [Chat](chats.md#chat) | Where. |
| `video_chat_id` | text | Its number. |
| `is_active` | true or false | `false`: it is over. |
| `title`? | text | Its name. |
| `member_count`? | number | How many are in it. |
| `start_date`? | number | When it will begin, if it is planned. |
| `duration`? | number | How many seconds it took. |
{: .fields }

**Update** `video_chat`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "video_chat_id": "6172839405162738495",
  "is_active": true,
  "title": "Weekly call",
  "member_count": 128
}
```

## NewLogin

Somebody has logged in to this account.

| Field | Type | Meaning |
|---|---|---|
| `session_id` | text | Give this to `confirmSession` or `terminateSession`. |
| `is_unconfirmed` | true or false | Nobody has said yet that it is right. |
| `date`? | number | When. |
| `device`? | text | With which device. |
| `location`? | text | From where. |
{: .fields }

**Update** `new_login`

```json
{
  "session_id": "8172635445362718293",
  "is_unconfirmed": false,
  "date": 1798416000,
  "device": "Pixel 9",
  "location": "Berlin, Germany"
}
```

## Connection

The connection to Telegram was lost or is there again.

| Field | Type | Meaning |
|---|---|---|
| `is_connected` | true or false | It is there. |
| `date` | number | When. |
{: .fields }

**Update** `connection`

```json
{
  "is_connected": true,
  "date": 1798416000
}
```

## ChatMemberUpdated

Somebody has joined, left, was promoted or restricted.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `from` | [User](chats.md#user) | Who has done it. |
| `date` | number | When. |
| `old_chat_member` | [ChatMember](members.md#chatmember) | What they were before. |
| `new_chat_member` | [ChatMember](members.md#chatmember) | What they are now. |
| `invite_link`? | [ChatInviteLink](members.md#chatinvitelink) | The link they have used. |
| `via_join_request`? | true or false | An administrator has let them in. |
| `via_chat_folder_invite_link`? | true or false | They came with a link to a folder. |
{: .fields }

**Update** `chat_member`, `my_chat_member`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "date": 1798416000,
  "old_chat_member": {"status": "administrator", "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}},
  "new_chat_member": {"status": "administrator", "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}
}
```

## ChatBoostUpdated

A chat was boosted.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Which chat. |
| `boost` | [ChatBoost](members.md#chatboost) | The boost. |
{: .fields }

**Update** `chat_boost`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "boost": {"boost_id": "5e1f…", "add_date": 1798416000, "expiration_date": 1801008000, "source": {"source": "premium"}}
}
```

## ChatBoostRemoved

A boost has ended.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Which chat. |
| `boost_id` | text | Its number. |
| `remove_date` | number | When. |
| `source` | [ChatBoostSource](members.md#chatboostsource) | Where it came from. |
{: .fields }

**Update** `removed_chat_boost`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "boost_id": "5e1f…",
  "remove_date": 1798502400,
  "source": {"source": "premium"}
}
```

## WebhookInfo

Where updates are sent to.

| Field | Type | Meaning |
|---|---|---|
| `url` | text | The address, empty if there is none. |
| `has_custom_certificate` | true or false | It has a certificate of its own. |
| `pending_update_count` | number | How many updates are waiting. |
| `max_connections`? | number | How many are sent at the same time. |
| `ip_address`? | text | The number of the server. |
| `allowed_updates`? | list of texts | The kinds that were asked for. |
| `last_error_date`? | number | When it went wrong the last time. |
| `last_error_message`? | text | What went wrong. |
{: .fields }

**Answer of** [`getWebhookInfo`](../bot-methods.md#sending-files-and-updates)

```json
{
  "url": "https://example.com/updates",
  "has_custom_certificate": false,
  "pending_update_count": 0,
  "max_connections": 40
}
```

