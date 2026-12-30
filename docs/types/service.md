---
title: Messages of Telegram itself
description: "What is inside the messages Telegram writes itself: somebody has joined, paid or changed the chat. They are fields of [Message](messages.md#message): InvitedUsers, PhoneCall, ChatBackground, Background, BackgroundFill, ChatTheme, …"
parent: Types
nav_order: 8
generated: true
---

# Messages of Telegram itself

What is inside the messages Telegram writes itself: somebody has joined, paid or changed the chat. They are fields of [Message](messages.md#message). A `?` means: the field is only there if there is something to say.

* [InvitedUsers](#invitedusers)
* [PhoneCall](#phonecall)
* [ChatBackground](#chatbackground)
* [Background](#background)
* [BackgroundFill](#backgroundfill)
* [ChatTheme](#chattheme)
* [NewOwner](#newowner)
* [CommunityLink](#communitylink)
* [Community](#community)
* [ProximityAlert](#proximityalert)
* [ChecklistTasksDone](#checklisttasksdone)
* [ChecklistTasksAdded](#checklisttasksadded)
* [PollOptionChange](#polloptionchange)
* [GameScore](#gamescore)
* [ProtectedContentChange](#protectedcontentchange)
* [SuggestedPostInfo](#suggestedpostinfo)
* [SuggestedPostChange](#suggestedpostchange)
* [PaidMessagePrice](#paidmessageprice)
* [DirectMessagePrice](#directmessageprice)
* [PaidMessagesRefunded](#paidmessagesrefunded)
* [GiftedPremium](#giftedpremium)
* [GiftedAmount](#giftedamount)
* [Giveaway](#giveaway)
* [GiveawayWinners](#giveawaywinners)
* [GiveawayCompleted](#giveawaycompleted)
* [GiveawayPrizeStars](#giveawayprizestars)
* [WebPage](#webpage)
* [Game](#game)
* [Invoice](#invoice)
* [Widget](#widget)
{: .names }

## InvitedUsers

People were invited to a video chat.

| Field | Type | Meaning |
|---|---|---|
| `users` | list of [User](chats.md#user) | Who. |
{: .fields }

**Part of** [Message](messages.md#message)

## PhoneCall

A phone call.

| Field | Type | Meaning |
|---|---|---|
| `call_id` | text | Its number. |
| `is_video` | true or false | With video. |
| `reason`? | text | Why it has ended: `missed`, `disconnect`, `hangup`, `busy`. Missing while it goes on. |
| `duration`? | number | How many seconds it took. |
{: .fields }

**Only for a call with more than two people**

| Field | Type | Meaning |
|---|---|---|
| `is_group`? | true or false | Always `true`. |
| `is_active`? | true or false | It goes on. |
| `other_members`? | list of [Chat](chats.md#chat) | Who else is in it. |
{: .fields }

**Part of** [Message](messages.md#message)

## ChatBackground

The background of a chat was changed.

| Field | Type | Meaning |
|---|---|---|
| `type` | [Background](#background) | The new one. |
{: .fields }

**Part of** [Message](messages.md#message)

## Background

What a background looks like.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `fill`, `wallpaper` (a picture), `pattern` or `chat_theme`. |
| `fill`? | [BackgroundFill](#backgroundfill) | The colours, for `fill` and `pattern`. |
| `document`? | [Document](media.md#document) | The picture, for `wallpaper` and `pattern`. |
| `theme_name`? | text | The emoji of the theme, for `chat_theme`. |
| `intensity`? | number | How strong a pattern is, from 0 to 100. |
| `dark_theme_dimming`? | number | How much darker it is at night, from 0 to 100. |
| `is_inverted`? | true or false | The pattern has the colours, not what is around it. |
| `is_blurred`? | true or false | The picture is not sharp. |
| `is_moving`? | true or false | It moves with the phone. |
{: .fields }

**Part of** [ChatBackground](#chatbackground)

## BackgroundFill

Colours of a background.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `solid`, `gradient` or `freeform_gradient`. |
| `color`? | number | The colour, for `solid`. |
| `top_color`? | number | The colour at the top, for `gradient`. |
| `bottom_color`? | number | The colour at the bottom, for `gradient`. |
| `rotation_angle`? | number | How much it is turned, for `gradient`. |
| `colors`? | list of numbers | Three or four colours, for `freeform_gradient`. |
{: .fields }

**Part of** [Background](#background)

## ChatTheme

The colours of a chat were changed.

| Field | Type | Meaning |
|---|---|---|
| `emoji`? | text | The emoji of the theme, empty if there is none now. |
| `gift`? | [UniqueGift](money.md#uniquegift) | The gift the colours come from. |
{: .fields }

**Part of** [Message](messages.md#message)

## NewOwner

A chat gets another owner.

| Field | Type | Meaning |
|---|---|---|
| `new_owner` | [User](chats.md#user) | Who. |
{: .fields }

**Part of** [Message](messages.md#message)

## CommunityLink

A chat belongs to a community.

| Field | Type | Meaning |
|---|---|---|
| `community` | [Community](#community) | Which one. |
{: .fields }

**Part of** [Message](messages.md#message)

## Community

Chats that belong together.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number. |
| `name` | text | Its name. |
{: .fields }

**Part of** [CommunityLink](#communitylink)

## ProximityAlert

Somebody with a moving place has come near.

| Field | Type | Meaning |
|---|---|---|
| `traveler` | [User](chats.md#user) | Who has moved. |
| `watcher` | [User](chats.md#user) | Who wanted to know. |
| `distance` | number | How many metres are between them. |
{: .fields }

**Part of** [Message](messages.md#message)

## ChecklistTasksDone

Tasks were ticked off or opened again.

| Field | Type | Meaning |
|---|---|---|
| `checklist_message`? | [Message](messages.md#message) | The message with the list. |
| `marked_as_done_task_ids` | list of numbers | Tasks that are done now. |
| `marked_as_not_done_task_ids` | list of numbers | Tasks that are open again. |
{: .fields }

**Part of** [Message](messages.md#message)

## ChecklistTasksAdded

Tasks were added.

| Field | Type | Meaning |
|---|---|---|
| `checklist_message`? | [Message](messages.md#message) | The message with the list. |
| `tasks` | list of [ChecklistTask](media.md#checklisttask) | The new tasks. |
{: .fields }

**Part of** [Message](messages.md#message)

## PollOptionChange

An answer was added to a poll or removed.

| Field | Type | Meaning |
|---|---|---|
| `poll_message`? | [Message](messages.md#message) | The message with the poll. |
| `option_persistent_id` | text | Number of the answer. |
| `option_text` | text | The answer. |
| `option_text_entities`? | list of [MessageEntity](messages.md#messageentity) | Custom emoji in it. |
{: .fields }

**Part of** [Message](messages.md#message)

## GameScore

Somebody has scored in a game.

| Field | Type | Meaning |
|---|---|---|
| `game_message`? | [Message](messages.md#message) | The message with the game. |
| `score` | number | How many points. |
{: .fields }

**Part of** [Message](messages.md#message)

## ProtectedContentChange

Forwarding in a private chat was allowed or forbidden.

| Field | Type | Meaning |
|---|---|---|
| `old_has_protected_content` | true or false | What it was before. |
| `new_has_protected_content` | true or false | What it is now, or what is asked for. |
| `is_expired`? | true or false | The question no longer counts. |
{: .fields }

**Part of** [Message](messages.md#message)

## SuggestedPostInfo

Price and date of a suggested post.

| Field | Type | Meaning |
|---|---|---|
| `state` | text | `pending`, `approved` or `declined`. |
| `price`? | [Price](money.md#price) | What is paid for it. |
| `send_date`? | number | When it shall be posted. |
{: .fields }

**Part of** [Message](messages.md#message)

## SuggestedPostChange

Something has happened with a suggested post.

| Field | Type | Meaning |
|---|---|---|
| `suggested_post_message`? | [Message](messages.md#message) | The message with the post. |
| `price`? | [Price](money.md#price) | What is paid for it. |
| `send_date`? | number | When it will be posted. |
| `comment`? | text | Why it was refused. |
| `reason`? | text | Why the money was given back: `post_deleted` or `payment_refunded`. |
| `currency`? | text | `XTR` for Telegram Stars or `TON`, if the money has arrived. |
| `amount`? | number | How much, for `TON`. |
| `star_amount`? | [StarAmount](account.md#staramount) | How much, for `XTR`. |
{: .fields }

**Part of** [Message](messages.md#message)

## PaidMessagePrice

What a message in this chat costs.

| Field | Type | Meaning |
|---|---|---|
| `paid_message_star_count` | number | How many Telegram Stars, 0 for nothing. |
{: .fields }

**Part of** [Message](messages.md#message)

## DirectMessagePrice

What a message to a channel costs.

| Field | Type | Meaning |
|---|---|---|
| `are_direct_messages_enabled` | true or false | People can write to it. |
| `direct_message_star_count` | number | How many Telegram Stars, 0 for nothing. |
{: .fields }

**Part of** [Message](messages.md#message)

## PaidMessagesRefunded

Stars for messages were given back.

| Field | Type | Meaning |
|---|---|---|
| `message_count` | number | How many messages. |
| `star_count` | number | How many Telegram Stars. |
{: .fields }

**Part of** [Message](messages.md#message)

## GiftedPremium

Telegram Premium as a gift.

| Field | Type | Meaning |
|---|---|---|
| `day_count`? | number | For how many days. |
| `code`? | text | The code, for `applyGiftCode`. |
| `currency`? | text | In what it was paid. |
| `amount`? | number | What it has cost, in the smallest unit of the currency. |
| `cryptocurrency`? | text | The same, if it was paid with crypto. |
| `cryptocurrency_amount`? | number | How much, in the smallest unit. |
| `text`? | text | What the giver says. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `boosted_chat`? | [Chat](chats.md#chat) | The chat that has given it away. |
| `is_from_giveaway`? | true or false | It comes from a giveaway. |
| `is_unclaimed`? | true or false | The winner has not taken it. |
{: .fields }

**Part of** [Message](messages.md#message)

## GiftedAmount

Telegram Stars or TON as a gift.

| Field | Type | Meaning |
|---|---|---|
| `currency` | text | In what it was paid. |
| `amount` | number | What it has cost, in the smallest unit of the currency. |
| `star_count`? | number | How many Telegram Stars it is. |
| `cryptocurrency`? | text | `TON`, or in what else it was paid. |
| `cryptocurrency_amount`? | text | How much, in the smallest unit. As text, because many languages cannot hold such a large number. |
| `transaction_id`? | text | Number of the payment. |
{: .fields }

**Part of** [Message](messages.md#message)

## Giveaway

Prizes are given away.

| Field | Type | Meaning |
|---|---|---|
| `chats` | list of [Chat](chats.md#chat) | Who wants to win has to be in these channels. |
| `winners_selection_date` | number | When the winners are drawn. |
| `winner_count` | number | How many can win. |
| `prize_description`? | text | What else there is to win. |
| `country_codes`? | list of texts | Only people from these countries can win. |
| `prize_star_count`? | number | How many Telegram Stars there are to win. |
| `premium_subscription_month_count`? | number | For how many months Telegram Premium is given. |
| `only_new_members`? | true or false | Only people who join now can win. |
| `has_public_winners`? | true or false | The winners will be shown. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## GiveawayWinners

Who has won in a giveaway.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | The channel that has given it. |
| `giveaway_message_id` | number | Number of the message with which it began. |
| `winners_selection_date` | number | When the winners were drawn. |
| `winner_count` | number | How many have won. |
| `winners` | list of [User](chats.md#user) | Up to 100 of them. |
| `additional_chat_count`? | number | How many other channels were part of it. |
| `prize_star_count`? | number | How many Telegram Stars they share. |
| `premium_subscription_month_count`? | number | For how many months they get Telegram Premium. |
| `unclaimed_prize_count`? | number | How many prizes nobody has taken. |
| `prize_description`? | text | What else there was to win. |
| `only_new_members`? | true or false | Only new members could win. |
| `was_refunded`? | true or false | It was called off, the money was given back. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## GiveawayCompleted

A giveaway without public winners is over.

| Field | Type | Meaning |
|---|---|---|
| `winner_count` | number | How many have won. |
| `unclaimed_prize_count`? | number | How many prizes nobody has taken. |
| `is_star_giveaway`? | true or false | The prize was Telegram Stars. |
| `giveaway_message`? | [Message](messages.md#message) | The message with which it began. |
{: .fields }

**Part of** [Message](messages.md#message)

## GiveawayPrizeStars

Telegram Stars won in a giveaway.

| Field | Type | Meaning |
|---|---|---|
| `star_count` | number | How many. |
| `transaction_id` | text | Number of the payment. |
| `boosted_chat` | [Chat](chats.md#chat) | The channel that has given them. |
| `giveaway_message_id` | number | Number of the message with which it began. |
| `is_unclaimed`? | true or false | The winner has not taken them. |
{: .fields }

**Part of** [Message](messages.md#message)

## WebPage

What the preview of a link shows.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number. |
| `url` | text | The address. |
| `display_url` | text | The address in short. |
| `type`? | text | `article`, `photo`, `video`, `telegram_channel`, …. |
| `site_name`? | text | The name of the website. |
| `title`? | text | The headline. |
| `description`? | text | The text below it. |
| `author`? | text | Who has written it. |
| `photo`? | list of [PhotoSize](media.md#photosize) | The picture in all its sizes. |
| `document`? | [Document](media.md#document) | A file it has. `audio`, `video`, `animation`, `voice`, `video_note` and `sticker` are the same for other kinds. |
| `audio`? | [Audio](media.md#audio) | A piece of music. |
| `video`? | [Video](media.md#video) | A video. |
| `animation`? | [Animation](media.md#animation) | A GIF. |
| `voice`? | [Voice](media.md#voice) | A voice message. |
| `video_note`? | [VideoNote](media.md#videonote) | A round video message. |
| `sticker`? | [Sticker](media.md#sticker) | A sticker. |
| `embed_url`? | text | The address of a player for it. |
| `embed_type`? | text | What the player is, such as `iframe`. |
| `embed_width`? | number | Width of the player. |
| `embed_height`? | number | Height of the player. |
| `duration`? | number | Length in seconds. |
| `has_large_media`? | true or false | The picture can be shown large. |
{: .fields }

**Part of** [Message](messages.md#message)

## Game

A game of a bot.

| Field | Type | Meaning |
|---|---|---|
| `title` | text | Its name. |
| `description` | text | What it is about. |
| `short_name` | text | Its name for `sendGame`. |
| `photo` | list of [PhotoSize](media.md#photosize) | The picture in all its sizes. |
| `animation`? | [Animation](media.md#animation) | A GIF of it. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## Invoice

A bill that can be paid.

| Field | Type | Meaning |
|---|---|---|
| `title` | text | What it is for. |
| `description` | text | The text below it. |
| `start_parameter` | text | What the bot gets with `/start` if the bill is opened from another chat. |
| `currency` | text | The currency, `XTR` for Telegram Stars. |
| `total_amount` | number | The price, in the smallest unit of the currency. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## Widget

A small web page inside a message.

| Field | Type | Meaning |
|---|---|---|
| `html` | text | The page. |
| `id`? | text | Its number, if it is shared. |
| `width`? | number | Width in pixels. |
| `height`? | number | Height in pixels. |
| `public_data`? | text | Data everybody sees. |
| `chat_data`? | text | Data for this chat. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

