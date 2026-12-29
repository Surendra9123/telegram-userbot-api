---
title: Messages and reactions
description: "A message and everything that can be inside it: Message, MessageEntity, MessageId, Messages, Quote, ExternalReply, …"
parent: Types
nav_order: 1
generated: true
---

# Messages and reactions

A message and everything that can be inside it. A `?` means: the field is only there if there is something to say.

* [Message](#message)
* [MessageEntity](#messageentity)
* [MessageId](#messageid)
* [Messages](#messages)
* [Quote](#quote)
* [ExternalReply](#externalreply)
* [Origin](#origin)
* [LinkPreviewOptions](#linkpreviewoptions)
* [StoryLink](#storylink)
* [ReactionType](#reactiontype)
* [ReactionCount](#reactioncount)
* [GivenReactions](#givenreactions)
* [GivenReaction](#givenreaction)
* [MessageViewer](#messageviewer)
* [Translation](#translation)
* [Transcription](#transcription)
* [AvailableReaction](#availablereaction)
* [AutoDeleteTimer](#autodeletetimer)
* [TopicChange](#topicchange)
* [VideoChatScheduled](#videochatscheduled)
* [VideoChatEnded](#videochatended)
* [BoostAdded](#boostadded)
{: .names }

## Message

A message in a chat. Also one Telegram writes itself, such as "Anna has joined the group".

| Field | Type | Meaning |
|---|---|---|
| `message_id` | number | Its number. Every channel and supergroup counts for itself |
| `date` | number | When it was sent. 0 if only the number of the message is known |
| `chat` | [Chat](chats.md#chat) | Where it is |
{: .fields }

**Who sent it**

| Field | Type | Meaning |
|---|---|---|
| `from`? | [User](chats.md#user) | The sender, if it was a person or a bot |
| `sender_chat`? | [Chat](chats.md#chat) | The sender, if it was written in the name of a channel or a group |
| `outgoing`? | true or false | It is from this account |
| `author_signature`? | text | Name of the author under a post in a channel |
| `via_bot`? | [User](chats.md#user) | The bot whose inline mode was used for it |
| `sender_boost_count`? | number | How many boosts the sender has given to the group |
| `paid_star_count`? | number | How many Telegram Stars the sender paid to write it |
| `is_mentioned`? | true or false | It mentions this account or answers it |
| `is_scheduled`? | true or false | It is not sent yet, see [Later](../user-methods.md#later) |
{: .fields }

**Text and media**

| Field | Type | Meaning |
|---|---|---|
| `text`? | text | The text, if there is no media |
| `entities`? | list of [MessageEntity](#messageentity) | Bold words, links and so on in `text` |
| `caption`? | text | The text under the media |
| `caption_entities`? | list of [MessageEntity](#messageentity) | The same for `caption` |
| `show_caption_above_media`? | true or false | The caption stands above the media |
| `media_type`? | text | Which kind of media it has: `photo`, `video`, `animation`, `audio`, `voice`, `video_note`, `document`, `sticker`, `location`, `venue`, `contact`, `dice`, `poll`, `checklist`, `paid_media`, `story`, `game`, `invoice`, `giveaway`, `giveaway_winners` or `unsupported` |
| `media_group_id`? | text | All parts of an album have the same one |
| `photo`? | list of [PhotoSize](media.md#photosize) | The photo in all its sizes, the largest is the last |
| `video`? | [Video](media.md#video) | A video |
| `animation`? | [Animation](media.md#animation) | A GIF or a video without sound. `document` is filled in too |
| `document`? | [Document](media.md#document) | A file |
| `audio`? | [Audio](media.md#audio) | A piece of music |
| `voice`? | [Voice](media.md#voice) | A voice message |
| `video_note`? | [VideoNote](media.md#videonote) | A round video message |
| `sticker`? | [Sticker](media.md#sticker) | A sticker |
| `location`? | [Location](media.md#location) | A place on the map, also one that moves |
| `venue`? | [Venue](media.md#venue) | A place with name and address |
| `contact`? | [Contact](media.md#contact) | A phone number |
| `dice`? | [Dice](media.md#dice) | A dice or another emoji with a random value |
| `poll`? | [Poll](media.md#poll) | A poll |
| `checklist`? | [Checklist](media.md#checklist) | A list of tasks |
| `paid_media`? | [PaidMediaInfo](media.md#paidmediainfo) | Photos and videos that cost Telegram Stars |
| `has_media_spoiler`? | true or false | The media is hidden until it is touched |
| `link_preview_options`? | [LinkPreviewOptions](#linkpreviewoptions) | How the preview of a link is shown, if that is not the usual way |
| `effect_id`? | text | The animation that was sent with the message |
{: .fields }

**Answers and forwards**

| Field | Type | Meaning |
|---|---|---|
| `reply_to_message`? | [Message](#message) | The message it answers. If the program has not seen that one since its start, only `message_id`, `chat` and `date: 0` |
| `external_reply`? | [ExternalReply](#externalreply) | The message it answers, if that is in another chat |
| `quote`? | [Quote](#quote) | The part of the other message that is quoted |
| `reply_to_story`? | [StoryLink](#storylink) | The story it answers |
| `forward_origin`? | [Origin](#origin) | Where it was forwarded from |
| `is_automatic_forward`? | true or false | A post of the channel that Telegram copied to its discussion group |
| `message_thread_id`? | number | The topic or the thread of comments it belongs to |
| `is_topic_message`? | true or false | It is in a topic of a forum |
{: .fields }

**State**

| Field | Type | Meaning |
|---|---|---|
| `edit_date`? | number | When it was changed the last time |
| `views`? | number | How often the post was seen |
| `forwards`? | number | How often it was forwarded |
| `reactions`? | list of [ReactionCount](#reactioncount) | The reactions to it |
| `has_protected_content`? | true or false | It cannot be forwarded or saved |
| `reply_markup`? | [ReplyMarkup](buttons.md#replymarkup) | The buttons under it |
| `reply_keyboard`? | [ReplyKeyboard](buttons.md#replykeyboard) | The keyboard a bot shows instead of the usual one |
{: .fields }

**Only in messages of Telegram itself**

| Field | Type | Meaning |
|---|---|---|
| `service_type`? | text | What has happened, by Telegram's name: `ChatAddUser`, `PinMessage`, `ChannelCreate`, … |
| `new_chat_members`? | list of [User](chats.md#user) | Who has joined or was added |
| `left_chat_member`? | [User](chats.md#user) | Who has left or was removed |
| `new_chat_title`? | text | The new name of the chat |
| `new_chat_photo`? | list of [PhotoSize](media.md#photosize) | The new photo of the chat |
| `delete_chat_photo`? | true or false | The photo of the chat was removed |
| `group_chat_created`? | true or false | The group was created |
| `supergroup_chat_created`? | true or false | The supergroup was created |
| `channel_chat_created`? | true or false | The channel was created |
| `migrate_to_chat_id`? | number | The group became a supergroup, this is its new number |
| `migrate_from_chat_id`? | number | The number it had as a group |
| `pinned_message`? | [Message](#message) | This message was pinned |
| `message_auto_delete_timer_changed`? | [AutoDeleteTimer](#autodeletetimer) | Messages are now deleted after this time |
| `forum_topic_created`? | [TopicChange](#topicchange) | A topic was opened |
| `forum_topic_edited`? | [TopicChange](#topicchange) | A topic got another name or icon |
| `forum_topic_closed`? | object | The topic was closed. An empty object, as the next three |
| `forum_topic_reopened`? | object | The topic was opened again |
| `general_forum_topic_hidden`? | object | The topic "General" was hidden |
| `general_forum_topic_unhidden`? | object | The topic "General" is shown again |
| `video_chat_scheduled`? | [VideoChatScheduled](#videochatscheduled) | A video chat is planned |
| `video_chat_started`? | object | A video chat has started. An empty object |
| `video_chat_ended`? | [VideoChatEnded](#videochatended) | A video chat is over |
| `boost_added`? | [BoostAdded](#boostadded) | Somebody has boosted the group |
{: .fields }

**Answer of** [`sendMessage`](../bot-methods.md#sending-files-and-updates), [`sendPhoto`](../bot-methods.md#sending-files-and-updates), [`sendVideo`](../bot-methods.md#sending-files-and-updates), [`sendAnimation`](../bot-methods.md#sending-files-and-updates), [`sendDocument`](../bot-methods.md#sending-files-and-updates), [`sendAudio`](../bot-methods.md#sending-files-and-updates), [`sendVoice`](../bot-methods.md#sending-files-and-updates), [`sendVideoNote`](../bot-methods.md#sending-files-and-updates), [`sendSticker`](../bot-methods.md#sending-files-and-updates) and [23 more methods](../types.md#what-every-method-answers)

**Update** `message`, `channel_post`, `edited_message`, `edited_channel_post`

**Part of** [Messages](#messages), [Clicked](buttons.md#clicked), [Chat](chats.md#chat), [ChatInfo](chats.md#chatinfo), [ChatEvent](members.md#chatevent), [Album](updates.md#album)

```json
{
  "message_id": 42,
  "date": 1798416000,
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "text": "Hello"
}
```

## MessageEntity

A part of a text that is more than plain text.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `bold`, `italic`, `underline`, `strikethrough`, `spoiler`, `code`, `pre`, `blockquote`, `expandable_blockquote`, `text_link`, `text_mention`, `custom_emoji`, `date_time`, and what Telegram finds by itself: `mention`, `hashtag`, `cashtag`, `bot_command`, `url`, `email`, `phone_number`, `bank_card_number`, `ton_address` |
| `offset` | number | Where it begins, counted in UTF-16 units: a letter is one, most emoji are two |
| `length` | number | How long it is, counted the same way |
| `url`? | text | Where a `text_link` leads |
| `user`? | [User](chats.md#user) | Who is meant by a `text_mention` |
| `language`? | text | The programming language of a `pre` |
| `custom_emoji_id`? | text | Number of the custom emoji |
| `unix_time`? | number | The moment a `date_time` shows |
| `date_time_format`? | text | How a `date_time` is written |
{: .fields }

**Part of** [Message](#message), [Quote](#quote), [Translation](#translation), [Poll](media.md#poll), [PollOption](media.md#polloption), [Checklist](media.md#checklist), [ChecklistTask](media.md#checklisttask), [Story](stories.md#story), [Album](updates.md#album), [DraftMessage](updates.md#draftmessage)

## MessageId

The number of a message that was copied or forwarded.

| Field | Type | Meaning |
|---|---|---|
| `message_id` | number | Its number in the new chat |
{: .fields }

**Answer of** [`forwardMessages`](../bot-methods.md#everything-else) (a list), [`copyMessage`](../bot-methods.md#everything-else), [`copyMessages`](../bot-methods.md#everything-else) (a list), [`copyMediaGroup`](../user-methods.md#people-and-messages) (a list), [`forwardMediaGroup`](../user-methods.md#people-and-messages) (a list)

```json
{
  "message_id": 42
}
```

## Messages

A page of messages, the newest first.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether |
| `messages` | list of [Message](#message) | This page |
| `next_offset`? | text | Give this as `offset` to get the next page. Only when all chats are searched |
{: .fields }

**Answer of** [`getChatHistory`](../user-methods.md#chats-history-and-members), [`searchMessages`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "messages": [
    {"message_id": 42, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "text": "Hello"}
  ]
}
```

## Quote

The part of a message that somebody quotes in an answer.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | The quoted words |
| `position` | number | Where they begin in the other message, counted in UTF-16 units |
| `is_manual`? | true or false | The writer chose these words, Telegram did not |
| `entities`? | list of [MessageEntity](#messageentity) | Bold words, links and so on in them |
{: .fields }

**Part of** [Message](#message)

## ExternalReply

The message somebody answers from another chat.

| Field | Type | Meaning |
|---|---|---|
| `origin` | [Origin](#origin) | Who wrote it |
| `chat`? | [Chat](chats.md#chat) | Where it is, if this account can know that |
| `message_id`? | number | Its number there |
| `media_type`? | text | Its kind of media, as in [Message](#message). The media itself is in a field of this name |
| `photo`? | list of [PhotoSize](media.md#photosize) | The photo in all its sizes |
| `video`? | [Video](media.md#video) | A video |
| `animation`? | [Animation](media.md#animation) | A GIF |
| `document`? | [Document](media.md#document) | A file |
| `audio`? | [Audio](media.md#audio) | A piece of music |
| `voice`? | [Voice](media.md#voice) | A voice message |
| `video_note`? | [VideoNote](media.md#videonote) | A round video message |
| `sticker`? | [Sticker](media.md#sticker) | A sticker |
| `location`? | [Location](media.md#location) | A place on the map |
| `venue`? | [Venue](media.md#venue) | A place with name and address |
| `contact`? | [Contact](media.md#contact) | A phone number |
| `dice`? | [Dice](media.md#dice) | A dice |
| `poll`? | [Poll](media.md#poll) | A poll |
| `checklist`? | [Checklist](media.md#checklist) | A list of tasks |
| `paid_media`? | [PaidMediaInfo](media.md#paidmediainfo) | Media that costs Telegram Stars |
| `has_media_spoiler`? | true or false | The media is hidden until it is touched |
{: .fields }

**Part of** [Message](#message)

## Origin

Where a forwarded or quoted message comes from.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `user`, `hidden_user` (does not want to be linked), `chat` (written in the name of a group) or `channel` |
| `date`? | number | When it was first sent |
| `sender_user`? | [User](chats.md#user) | The sender, for `user` |
| `sender_user_name`? | text | The name of the sender, for `hidden_user` |
| `sender_chat`? | [Chat](chats.md#chat) | The group, for `chat` |
| `chat`? | [Chat](chats.md#chat) | The channel, for `channel` |
| `message_id`? | number | Number of the post in the channel |
| `author_signature`? | text | Name of the author under the post |
{: .fields }

**Part of** [Message](#message), [ExternalReply](#externalreply), [Album](updates.md#album)

## LinkPreviewOptions

How the preview of a link is shown.

| Field | Type | Meaning |
|---|---|---|
| `url`? | text | The link that is shown |
| `prefer_small_media`? | true or false | With a small picture |
| `prefer_large_media`? | true or false | With a large picture |
| `show_above_text`? | true or false | Above the text and not below it |
{: .fields }

**Part of** [Message](#message)

## StoryLink

A story, only by its number.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Number of the story, for `getStories` |
| `chat`? | [Chat](chats.md#chat) | Whose story it is |
{: .fields }

**Part of** [Message](#message)

## ReactionType

One reaction.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `emoji`, `custom_emoji` or `paid` (a star) |
| `emoji`? | text | The emoji, for `emoji` |
| `custom_emoji_id`? | text | Number of the custom emoji, for `custom_emoji` |
{: .fields }

**Part of** [ReactionCount](#reactioncount), [GivenReaction](#givenreaction), [Chat](chats.md#chat), [Story](stories.md#story), [StoryViewer](stories.md#storyviewer), [MessageReaction](updates.md#messagereaction)

## ReactionCount

How many people have given the same reaction.

| Field | Type | Meaning |
|---|---|---|
| `type` | [ReactionType](#reactiontype) | The reaction |
| `total_count` | number | How many |
| `is_chosen`? | true or false | This account is one of them |
{: .fields }

**Part of** [Message](#message), [Story](stories.md#story), [MessageReactionCount](updates.md#messagereactioncount)

## GivenReactions

Who has reacted to a message.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many reactions there are |
| `reactions` | list of [GivenReaction](#givenreaction) | This page of them |
| `next_offset`? | text | Give this as `offset` to get the next page |
{: .fields }

**Answer of** [`getMessageReactions`](../user-methods.md#people-and-messages)

```json
{
  "total_count": 128,
  "reactions": [{"type": {"type": "emoji", "emoji": "👍"}, "date": 1798416000, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}]
}
```

## GivenReaction

A reaction and who has given it.

| Field | Type | Meaning |
|---|---|---|
| `type` | [ReactionType](#reactiontype) | The reaction |
| `date` | number | When |
| `user`? | [User](chats.md#user) | Who, if it was a person |
| `chat`? | [Chat](chats.md#chat) | Who, if it was given in the name of a channel |
| `is_big`? | true or false | With the large animation |
{: .fields }

**Part of** [GivenReactions](#givenreactions)

## MessageViewer

Somebody who has read a message.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who |
| `date` | number | When |
{: .fields }

**Answer of** [`getMessageViewers`](../user-methods.md#people-and-messages) (a list)

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "date": 1798416000
}
```

## Translation

A translated text.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | The text in the other language |
| `entities`? | list of [MessageEntity](#messageentity) | Bold words, links and so on in it |
{: .fields }

**Answer of** [`translateText`](../user-methods.md#people-and-messages)

```json
{
  "text": "Hello"
}
```

## Transcription

The words of a voice or video message.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | What was said |
| `is_final` | true or false | `false`: Telegram is still listening, ask again later |
{: .fields }

**Answer of** [`transcribeAudio`](../user-methods.md#people-and-messages)

```json
{
  "text": "See you at eight",
  "is_final": true
}
```

## AvailableReaction

An emoji that can be used as a reaction.

| Field | Type | Meaning |
|---|---|---|
| `emoji` | text | The emoji |
| `title` | text | Its name |
| `is_premium` | true or false | Only with Telegram Premium |
{: .fields }

**Answer of** [`getAvailableReactions`](../user-methods.md#people-and-messages) (a list)

```json
{
  "emoji": "👍",
  "title": "Thumbs Up",
  "is_premium": false
}
```

## AutoDeleteTimer

After how long messages of a chat are deleted.

| Field | Type | Meaning |
|---|---|---|
| `message_auto_delete_time` | number | Seconds, 0: never |
{: .fields }

**Part of** [Message](#message)

## TopicChange

What was set when a topic was opened or changed.

| Field | Type | Meaning |
|---|---|---|
| `name`? | text | The name |
| `icon_color`? | number | Colour of the icon, as RGB |
| `icon_custom_emoji_id`? | text | The custom emoji that is the icon, empty if it was taken away |
| `is_name_implicit`? | true or false | The name was not chosen by a person |
{: .fields }

**Part of** [Message](#message)

## VideoChatScheduled

A planned video chat.

| Field | Type | Meaning |
|---|---|---|
| `start_date` | number | When it will begin |
{: .fields }

**Part of** [Message](#message)

## VideoChatEnded

A video chat that is over.

| Field | Type | Meaning |
|---|---|---|
| `duration` | number | How many seconds it took |
{: .fields }

**Part of** [Message](#message)

## BoostAdded

Somebody has boosted the group.

| Field | Type | Meaning |
|---|---|---|
| `boost_count` | number | How many boosts were given |
{: .fields }

**Part of** [Message](#message)

