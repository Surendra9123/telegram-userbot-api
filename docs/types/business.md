---
title: Business accounts
description: "A business account can let a bot answer for it, and greet its customers: BusinessConnection, BusinessRights, DeletedBusinessMessages, ConnectedBot, BusinessChatLink, BusinessIntro, …"
parent: Types
nav_order: 10
generated: true
---

# Business accounts

A business account can let a bot answer for it, and greet its customers. A `?` means: the field is only there if there is something to say.

* [BusinessConnection](#businessconnection)
* [BusinessRights](#businessrights)
* [DeletedBusinessMessages](#deletedbusinessmessages)
* [ConnectedBot](#connectedbot)
* [BusinessChatLink](#businesschatlink)
* [BusinessIntro](#businessintro)
* [BusinessLocation](#businesslocation)
* [BusinessOpeningHours](#businessopeninghours)
* [OpeningHours](#openinghours)
{: .names }

## BusinessConnection

A business account has connected a bot.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this as `business_connection_id` to every method that shall work for this account. |
| `user` | [User](chats.md#user) | The business account. |
| `user_chat_id` | number | Write to them with this `chat_id`. |
| `date` | number | Since when. |
| `is_enabled` | true or false | `false`: they have ended it. |
| `rights`? | [BusinessRights](#businessrights) | What the bot may do. |
{: .fields }

**Answer of** [`getBusinessConnection`](../bots.md#business-accounts)

**Update** `business_connection`

```json
{
  "id": "Kx3mQ9…",
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "user_chat_id": 1234567,
  "date": 1798416000,
  "is_enabled": true
}
```

## BusinessRights

What a bot may do for a business account.

| Field | Type | Meaning |
|---|---|---|
| `can_reply`? | true or false | Write in chats that were active in the last 24 hours. |
| `can_read_messages`? | true or false | Mark messages as read. |
| `can_delete_sent_messages`? | true or false | Delete its own messages. |
| `can_delete_all_messages`? | true or false | Delete all messages. |
| `can_edit_name`? | true or false | Change the name. |
| `can_edit_bio`? | true or false | Change the bio. |
| `can_edit_profile_photo`? | true or false | Change the photo. |
| `can_edit_username`? | true or false | Change the username. |
| `can_view_gifts_and_stars`? | true or false | See gifts and Telegram Stars. |
| `can_convert_gifts_to_stars`? | true or false | Turn gifts into Telegram Stars. |
| `can_change_gift_settings`? | true or false | Change which gifts are taken. |
| `can_transfer_and_upgrade_gifts`? | true or false | Upgrade gifts and give them away. |
| `can_transfer_stars`? | true or false | Take Telegram Stars. |
| `can_manage_stories`? | true or false | Post and change stories. |
{: .fields }

**Part of** [BusinessConnection](#businessconnection), [ConnectedBot](#connectedbot)

## DeletedBusinessMessages

Messages in a chat of a business account were deleted.

| Field | Type | Meaning |
|---|---|---|
| `business_connection_id` | text | Of which account. |
| `chat` | [Chat](chats.md#chat) | Where. |
| `message_ids` | list of numbers | Their numbers. |
{: .fields }

**Update** `deleted_business_messages`

```json
{
  "business_connection_id": "Kx3mQ9…",
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "message_ids": [42]
}
```

## ConnectedBot

A bot that works for this account.

| Field | Type | Meaning |
|---|---|---|
| `bot` | [User](chats.md#user) | The bot. |
| `rights` | [BusinessRights](#businessrights) | What it may do. |
| `date`? | number | Since when. |
| `device`? | text | The device it was connected with. |
| `location`? | text | From where. |
{: .fields }

**Answer of** [`getBusinessConnections`](../bots.md#business-accounts) (a list)

```json
{
  "bot": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "rights": {}
}
```

## BusinessChatLink

A link that opens a chat with this account and has a text ready.

| Field | Type | Meaning |
|---|---|---|
| `business_chat_link` | text | The link. |
| `text` | text | The text. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `title`? | text | Its name, only you see it. |
| `view_count` | number | How often it was opened. |
{: .fields }

**Answer of** [`getBusinessChatLinks`](../bots.md#business-accounts) (a list), [`createBusinessChatLink`](../bots.md#business-accounts), [`editBusinessChatLink`](../bots.md#business-accounts)

```json
{
  "business_chat_link": "https://t.me/m/AbCdEfGh",
  "text": "Hello, I have a question",
  "view_count": 12
}
```

## BusinessIntro

The greeting in an empty chat.

| Field | Type | Meaning |
|---|---|---|
| `title` | text | The headline. |
| `message` | text | The text. |
| `sticker`? | [Sticker](media.md#sticker) | The sticker. |
{: .fields }

**Part of** [Chat](chats.md#chat)

## BusinessLocation

Where a business is.

| Field | Type | Meaning |
|---|---|---|
| `address` | text | The address. |
| `location`? | [Location](media.md#location) | The place on the map. |
{: .fields }

**Part of** [Chat](chats.md#chat)

## BusinessOpeningHours

When a business is open.

| Field | Type | Meaning |
|---|---|---|
| `time_zone_name` | text | The time zone, such as `Europe/Berlin`. |
| `opening_hours` | list of [OpeningHours](#openinghours) | The times. |
{: .fields }

**Part of** [Chat](chats.md#chat)

## OpeningHours

One time a business is open. Minutes are counted from Monday 0:00.

| Field | Type | Meaning |
|---|---|---|
| `opening_minute` | number | From. |
| `closing_minute` | number | Until. |
{: .fields }

**Part of** [BusinessOpeningHours](#businessopeninghours)

