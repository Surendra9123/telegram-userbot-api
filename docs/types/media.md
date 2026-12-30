---
title: Files and media
description: "What a message or a story can carry. A `file_id` can be sent again without uploading, and [downloaded](../files.md): PhotoSize, LivePhoto, Video, Animation, Audio, Document, …"
parent: Types
nav_order: 3
generated: true
---

# Files and media

What a message or a story can carry. A `file_id` can be sent again without uploading, and [downloaded](../files.md). A `?` means: the field is only there if there is something to say.

* [PhotoSize](#photosize)
* [LivePhoto](#livephoto)
* [Video](#video)
* [Animation](#animation)
* [Audio](#audio)
* [Document](#document)
* [Voice](#voice)
* [VideoNote](#videonote)
* [Sticker](#sticker)
* [StickerSet](#stickerset)
* [StickerSetInfo](#stickersetinfo)
* [StickerSets](#stickersets)
* [FoundStickers](#foundstickers)
* [StickerSetName](#stickersetname)
* [File](#file)
* [Location](#location)
* [Venue](#venue)
* [Contact](#contact)
* [Dice](#dice)
* [Poll](#poll)
* [PollAnswer](#pollanswer)
* [PollOption](#polloption)
* [Checklist](#checklist)
* [ChecklistTask](#checklisttask)
* [PaidMediaInfo](#paidmediainfo)
* [PaidMedia](#paidmedia)
{: .names }

## PhotoSize

A photo in one size, or a small picture of another file.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file, for every account. It cannot be sent or downloaded. |
| `width` | number | Width in pixels. |
| `height` | number | Height in pixels. |
| `file_size`? | number | Size in bytes. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [LivePhoto](#livephoto), [Video](#video), [Animation](#animation), [Audio](#audio), [Document](#document), [VideoNote](#videonote), [Sticker](#sticker), [PaidMedia](#paidmedia), [UserProfilePhotos](chats.md#userprofilephotos), [ChatEvent](members.md#chatevent), [Story](stories.md#story), [WebPage](service.md#webpage), [Game](service.md#game), [RichBlock](rich.md#richblock), [SponsoredMessage](feed.md#sponsoredmessage)

## LivePhoto

A photo that moves.

| Field | Type | Meaning |
|---|---|---|
| `photo` | list of [PhotoSize](#photosize) | The photo in all its sizes. |
| `file_id` | text | Sends or downloads the video. |
| `file_unique_id` | text | Always the same for the same file. |
| `width` | number | Width in pixels. |
| `height` | number | Height in pixels. |
| `duration` | number | Length in seconds. |
| `mime_type`? | text | The kind of file. |
| `file_size`? | number | Size in bytes. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [SponsoredMessage](feed.md#sponsoredmessage)

## Video

A video.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `width` | number | Width in pixels. |
| `height` | number | Height in pixels. |
| `duration` | number | Length in seconds. |
| `file_name`? | text | Name of the file. |
| `mime_type`? | text | Kind of file, such as `video/mp4`. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | A small picture of it. |
| `cover`? | list of [PhotoSize](#photosize) | The picture that is shown before it plays, in all sizes. |
| `start_timestamp`? | number | The second at which it starts. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [PaidMedia](#paidmedia), [Story](stories.md#story), [WebPage](service.md#webpage), [RichBlock](rich.md#richblock), [SponsoredMessage](feed.md#sponsoredmessage)

## Animation

A GIF or a video without sound.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `width` | number | Width in pixels. |
| `height` | number | Height in pixels. |
| `duration` | number | Length in seconds. |
| `file_name`? | text | Name of the file. |
| `mime_type`? | text | Kind of file. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | A small picture of it. |
{: .fields }

**Answer of** [`getGifs`](../user-methods.md#people-and-messages) (a list)

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [WebPage](service.md#webpage), [Game](service.md#game), [RichBlock](rich.md#richblock), [SponsoredMessage](feed.md#sponsoredmessage)

```json
{
  "file_id": "AgACAgIAAxkB…",
  "file_unique_id": "AQADuL0xG8",
  "width": 1280,
  "height": 720,
  "duration": 12
}
```

## Audio

A piece of music.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `duration` | number | Length in seconds. |
| `performer`? | text | Who plays it. |
| `title`? | text | What it is called. |
| `file_name`? | text | Name of the file. |
| `mime_type`? | text | Kind of file, such as `audio/mpeg`. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | The cover of the album. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [Chat](chats.md#chat), [WebPage](service.md#webpage), [RichBlock](rich.md#richblock), [ProfileAudios](feed.md#profileaudios)

## Document

Any other file.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `file_name`? | text | Name of the file. |
| `mime_type`? | text | Kind of file, such as `application/pdf`. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | A small picture of it. |
| `duration`? | number | Length in seconds, only for an animation. |
| `width`? | number | Width in pixels, only for an animation. |
| `height`? | number | Height in pixels, only for an animation. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [Background](service.md#background), [WebPage](service.md#webpage), [RichBlock](rich.md#richblock), [SponsoredMessage](feed.md#sponsoredmessage)

## Voice

A voice message.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `duration` | number | Length in seconds. |
| `mime_type`? | text | Kind of file, usually `audio/ogg`. |
| `file_size`? | number | Size in bytes. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [WebPage](service.md#webpage), [RichBlock](rich.md#richblock)

## VideoNote

A round video message.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `length` | number | Width and height in pixels. |
| `duration` | number | Length in seconds. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | A small picture of it. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [WebPage](service.md#webpage)

## Sticker

A sticker or a custom emoji.

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `type` | text | `regular`, `mask` or `custom_emoji`. |
| `width` | number | Width in pixels. |
| `height` | number | Height in pixels. |
| `is_animated` | true or false | It is a drawing that moves (`.tgs`) |
| `is_video` | true or false | It is a video (`.webm`) |
| `emoji`? | text | The emoji it stands for. |
| `set_name`? | text | The set it belongs to, for `getStickerSet`. |
| `custom_emoji_id`? | text | Its number as a custom emoji. |
| `file_size`? | number | Size in bytes. |
| `thumbnail`? | [PhotoSize](#photosize) | A small picture of it. |
{: .fields }

**Answer of** [`getForumTopicIconStickers`](../bot-methods.md#everything-else) (a list), [`getCustomEmojiStickers`](../bot-methods.md#everything-else) (a list), [`getFavoriteStickers`](../user-methods.md#stickers) (a list), [`getRecentStickers`](../user-methods.md#stickers) (a list)

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [StickerSet](#stickerset), [FoundStickers](#foundstickers), [WebPage](service.md#webpage), [BusinessIntro](business.md#businessintro), [Gift](money.md#gift), [GiftAttribute](money.md#giftattribute), [GiftCollection](money.md#giftcollection), [MessageEffect](feed.md#messageeffect)

```json
{
  "file_id": "AgACAgIAAxkB…",
  "file_unique_id": "AQADuL0xG8",
  "type": "regular",
  "width": 1280,
  "height": 720,
  "is_animated": false,
  "is_video": false
}
```

## StickerSet

A set of stickers with everything in it.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | Its name, as in `t.me/addstickers/name`. |
| `title` | text | What it is called. |
| `sticker_type` | text | `regular`, `mask` or `custom_emoji`. |
| `stickers` | list of [Sticker](#sticker) | The stickers. |
{: .fields }

**Answer of** [`getStickerSet`](../bot-methods.md#everything-else)

```json
{
  "name": "Animals",
  "title": "Animals",
  "sticker_type": "regular",
  "stickers": [
    {"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "type": "regular", "width": 1280, "height": 720, "is_animated": false, "is_video": false}
  ]
}
```

## StickerSetInfo

A set of stickers of this account.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | Its name, for `getStickerSet`. |
| `title` | text | What it is called. |
| `sticker_type` | text | `regular`, `mask` or `custom_emoji`. |
| `sticker_count` | number | How many stickers it has. |
| `sticker_set_id`? | text | Its number, for `setStickerSetOrder`. Not from `getMyStickerSets`. |
{: .fields }

**Answer of** [`getMyStickerSets`](../user-methods.md#stickers) (a list), [`searchStickerSets`](../user-methods.md#stickers) (a list), [`searchEmojiStickerSets`](../user-methods.md#stickers) (a list), [`getFeaturedStickerSets`](../user-methods.md#stickers) (a list)

**Part of** [StickerSets](#stickersets)

```json
{
  "name": "Animals",
  "title": "Animals",
  "sticker_type": "regular",
  "sticker_count": 40
}
```

## StickerSets

The sticker sets this account has made.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `sticker_sets` | list of [StickerSetInfo](#stickersetinfo) | This page. |
{: .fields }

**Answer of** [`getOwnedStickerSets`](../user-methods.md#stickers)

```json
{
  "total_count": 128,
  "sticker_sets": [{"name": "Animals", "title": "Animals", "sticker_type": "regular", "sticker_count": 40}]
}
```

## FoundStickers

What a search for stickers has found.

| Field | Type | Meaning |
|---|---|---|
| `stickers` | list of [Sticker](#sticker) | This page. |
| `next_offset`? | number | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`searchStickers`](../user-methods.md#stickers)

```json
{
  "stickers": [
    {"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "type": "regular", "width": 1280, "height": 720, "is_animated": false, "is_video": false}
  ]
}
```

## StickerSetName

A name for a sticker set that is still free.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | The name. |
{: .fields }

**Answer of** [`getSuggestedStickerSetName`](../user-methods.md#stickers)

```json
{
  "name": "animals_by_anna"
}
```

## File

A file that is ready for download. How to get it: [Files](../files.md)

| Field | Type | Meaning |
|---|---|---|
| `file_id` | text | Sends or downloads the file. |
| `file_unique_id` | text | Always the same for the same file. |
| `file_path`? | text | Goes behind `/file/user<token>/` in the address of the download, only from `getFile`. |
| `file_size`? | number | Size in bytes. |
{: .fields }

**Answer of** [`uploadStickerFile`](../user-methods.md#stickers), [`getFile`](../bot-methods.md#sending-files-and-updates)

```json
{
  "file_id": "AgACAgIAAxkB…",
  "file_unique_id": "AQADuL0xG8",
  "file_size": 84213
}
```

## Location

A place on the map.

| Field | Type | Meaning |
|---|---|---|
| `latitude` | decimal number | Degrees north. |
| `longitude` | decimal number | Degrees east. |
| `horizontal_accuracy`? | decimal number | How exact it is, in metres. |
| `live_period`? | number | It moves for this many seconds after it was sent. |
| `heading`? | number | The direction of the movement in degrees, 1 to 360. |
| `proximity_alert_radius`? | number | Telegram says when somebody else is closer than this, in metres. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [Venue](#venue), [ChatLocation](chats.md#chatlocation), [InlineQuery](bots.md#inlinequery), [ChosenInlineResult](bots.md#choseninlineresult), [BusinessLocation](business.md#businesslocation), [RichBlock](rich.md#richblock)

## Venue

A place with name and address.

| Field | Type | Meaning |
|---|---|---|
| `location` | [Location](#location) | Where it is. |
| `title` | text | Its name. |
| `address` | text | Its address. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## Contact

A phone number that was sent.

| Field | Type | Meaning |
|---|---|---|
| `phone_number` | text | The number. |
| `first_name` | text | First name. |
| `last_name`? | text | Last name. |
| `vcard`? | text | More about the person, as a vCard. |
| `user_id`? | number | Number of the account at Telegram, if there is one. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## Dice

An emoji with a random value.

| Field | Type | Meaning |
|---|---|---|
| `emoji` | text | 🎲, 🎯, 🏀, ⚽, 🎳 or 🎰. |
| `value` | number | The value: 1 to 6, for 🏀 and ⚽ up to 5, for 🎰 up to 64. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## Poll

A poll or a quiz.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number. |
| `question`? | text | The question. `null` in updates about a poll the program has not seen since its start. |
| `question_entities`? | list of [MessageEntity](messages.md#messageentity) | Custom emoji in the question. |
| `options` | list of [PollOption](#polloption) | The answers people can choose. |
| `total_voter_count` | number | How many people have voted. |
| `is_closed` | true or false | Nobody can vote any more. |
| `is_anonymous` | true or false | Nobody can see who has voted for what. |
| `type` | text | `regular` or `quiz`. |
| `allows_multiple_answers` | true or false | More than one answer can be chosen. |
| `allows_revoting` | true or false | A vote can be changed. |
| `members_only` | true or false | Only members of the channel can vote. |
| `country_codes`? | list of texts | Only people from these countries can vote. |
| `correct_option_ids`? | list of numbers | Which answers of a quiz are right, counted from 0. Only after voting. |
| `chosen_option_ids`? | list of numbers | What this account has voted for, counted from 0. |
| `explanation`? | text | The explanation of the right answer. |
| `explanation_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `open_period`? | number | How many seconds it stays open. |
| `close_date`? | number | When it closes. |
{: .fields }

**Answer of** [`stopPoll`](../bot-methods.md#everything-else), [`votePoll`](../user-methods.md#chats-history-and-members)

**Update** `poll`

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

```json
{
  "id": "5143298716253748596",
  "question": "Pizza or pasta?",
  "options": [{"persistent_id": "MA==", "text": "Pizza", "voter_count": 5}],
  "total_voter_count": 8,
  "is_closed": false,
  "is_anonymous": true,
  "type": "regular",
  "allows_multiple_answers": false,
  "allows_revoting": false,
  "members_only": false
}
```

## PollAnswer

Who has voted for what in a poll that is not anonymous. Telegram only says it to the bot that sent the poll.

| Field | Type | Meaning |
|---|---|---|
| `poll_id` | text | Number of the poll. |
| `user`? | [User](chats.md#user) | Who, if it was a person. |
| `voter_chat`? | [Chat](chats.md#chat) | Who, if it was a channel. |
| `option_ids` | list of numbers | What they have chosen, counted from 0. Empty if the vote was taken back. |
| `option_persistent_ids` | list of texts | The same as `persistent_id` of each [answer](#polloption) |
{: .fields }

**Update** `poll_answer`

```json
{
  "poll_id": "5143298716253748596",
  "option_ids": [0],
  "option_persistent_ids": ["MA=="]
}
```

## PollOption

One answer of a poll.

| Field | Type | Meaning |
|---|---|---|
| `persistent_id` | text | Number of the answer that never changes, also if answers are added. |
| `text` | text | The answer. |
| `text_entities`? | list of [MessageEntity](messages.md#messageentity) | Custom emoji in it. |
| `voter_count` | number | How many have chosen it. 0 as long as this account cannot see the result. |
{: .fields }

**Part of** [Poll](#poll)

## Checklist

A list of tasks.

| Field | Type | Meaning |
|---|---|---|
| `title` | text | What it is called. |
| `title_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in the title. |
| `tasks` | list of [ChecklistTask](#checklisttask) | The tasks. |
| `others_can_add_tasks`? | true or false | Others can add tasks too. |
| `others_can_mark_tasks_as_done`? | true or false | Others can tick them off too. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## ChecklistTask

One task of a list.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number, for `markChecklistTasks`. |
| `text` | text | What is to be done. |
| `text_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `completed_by_user`? | [User](chats.md#user) | Who has done it. |
| `completed_by_chat`? | [Chat](chats.md#chat) | Who has done it, if it was ticked off in the name of a channel. |
| `completion_date`? | number | When it was done. |
{: .fields }

**Part of** [Checklist](#checklist), [ChecklistTasksAdded](service.md#checklisttasksadded)

## PaidMediaInfo

Photos and videos that cost Telegram Stars.

| Field | Type | Meaning |
|---|---|---|
| `star_count` | number | The price. |
| `paid_media` | list of [PaidMedia](#paidmedia) | What there is for it. |
{: .fields }

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply)

## PaidMedia

One photo or video that costs Telegram Stars.

| Field | Type | Meaning |
|---|---|---|
| `type`? | text | `photo`, `video`, or `preview` if it is not paid yet. |
| `photo`? | list of [PhotoSize](#photosize) | The photo in all its sizes. |
| `video`? | [Video](#video) | The video. |
| `width`? | number | Width in pixels, for `preview`. |
| `height`? | number | Height in pixels, for `preview`. |
| `duration`? | number | Length in seconds, for the `preview` of a video. |
{: .fields }

**Part of** [PaidMediaInfo](#paidmediainfo)

