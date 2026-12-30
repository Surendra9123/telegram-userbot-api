---
title: Newsfeed and search
description: "Posts of all channels in one list, recommendations, advertisements and effects: Newsfeed, FeedPosition, RecommendedNewsfeed, FeedItem, NewsfeedCategories, NewsfeedCategory, …"
parent: Types
nav_order: 14
generated: true
---

# Newsfeed and search

Posts of all channels in one list, recommendations, advertisements and effects. A `?` means: the field is only there if there is something to say.

* [Newsfeed](#newsfeed)
* [FeedPosition](#feedposition)
* [RecommendedNewsfeed](#recommendednewsfeed)
* [FeedItem](#feeditem)
* [NewsfeedCategories](#newsfeedcategories)
* [NewsfeedCategory](#newsfeedcategory)
* [SponsoredMessages](#sponsoredmessages)
* [SponsoredMessage](#sponsoredmessage)
* [SponsoredReport](#sponsoredreport)
* [ReportOption](#reportoption)
* [MessageEffect](#messageeffect)
* [ProfileAudios](#profileaudios)
* [ViewCount](#viewcount)
{: .names }

## Newsfeed

A part of the newsfeed, the newest first.

| Field | Type | Meaning |
|---|---|---|
| `messages` | list of [Message](messages.md#message) | The posts. |
| `first_position`? | [FeedPosition](#feedposition) | Where this part begins. |
| `next_position`? | [FeedPosition](#feedposition) | Give this as `position` to get older posts. |
| `read_position`? | [FeedPosition](#feedposition) | Up to here everything was read. |
{: .fields }

**Answer of** [`getNewsfeed`](../user-methods.md#newsfeed-and-advertisements)

```json
{
  "messages": [
    {"message_id": 42, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "text": "Hello"}
  ]
}
```

## FeedPosition

A place in the newsfeed.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When the post was written. |
| `chat_id` | number | The channel. |
| `message_id` | number | The post. |
{: .fields }

**Part of** [Newsfeed](#newsfeed)

## RecommendedNewsfeed

Posts Telegram recommends.

| Field | Type | Meaning |
|---|---|---|
| `items` | list of [FeedItem](#feeditem) | The posts. |
| `recommendation_id`? | text | Number of this recommendation. |
{: .fields }

**Answer of** [`getRecommendedNewsfeed`](../user-methods.md#newsfeed-and-advertisements)

```json
{
  "items": [
    {"type": "message", "message": {"message_id": 42, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "text": "Hello"}}
  ]
}
```

## FeedItem

One recommendation.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `message`, `album` or `categories` (Telegram asks what you like) |
| `message`? | [Message](messages.md#message) | The post. |
| `messages`? | list of [Message](messages.md#message) | The parts of an album. |
{: .fields }

**Part of** [RecommendedNewsfeed](#recommendednewsfeed)

## NewsfeedCategories

What the recommendations can be about.

| Field | Type | Meaning |
|---|---|---|
| `categories` | list of [NewsfeedCategory](#newsfeedcategory) | All there are. |
| `selected_category_ids` | list of numbers | Those that were chosen. |
{: .fields }

**Answer of** [`getNewsfeedCategories`](../user-methods.md#newsfeed-and-advertisements)

```json
{
  "categories": [{"id": 4, "title": "Science"}],
  "selected_category_ids": [4]
}
```

## NewsfeedCategory

Something the recommendations can be about.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number. |
| `title` | text | Its name. |
| `emoji`? | text | The emoji for it. |
| `custom_emoji_id`? | text | The custom emoji for it. |
{: .fields }

**Part of** [NewsfeedCategories](#newsfeedcategories)

## SponsoredMessages

Advertisements.

| Field | Type | Meaning |
|---|---|---|
| `messages` | list of [SponsoredMessage](#sponsoredmessage) | The advertisements. |
| `messages_between`? | number | How many posts shall be between two of them. |
| `first_after_messages`? | number | After how many posts the first one shall come. |
| `start_delay`? | number | After how many seconds the first one shall come, in a video. |
| `between_delay`? | number | How many seconds shall be between two of them, in a video. |
{: .fields }

**Answer of** [`getNewsfeedSponsoredMessages`](../user-methods.md#newsfeed-and-advertisements), [`getSponsoredMessages`](../user-methods.md#newsfeed-and-advertisements)

```json
{
  "messages": [
    {"sponsored_message_id": "AbC…", "url": "https://example.com/updates", "title": "Coffee to go", "text": "Around the corner", "button_text": "Open"}
  ]
}
```

## SponsoredMessage

An advertisement.

| Field | Type | Meaning |
|---|---|---|
| `sponsored_message_id` | text | Its number, for `viewSponsoredMessage`. |
| `url` | text | Where it leads. |
| `title` | text | The headline. |
| `text` | text | The text. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `button_text` | text | What stands on the button. |
| `sponsor_photo`? | list of [PhotoSize](media.md#photosize) | The picture of who has paid for it. |
| `sponsor_info`? | text | Who has paid for it. |
| `additional_info`? | text | What else has to be said about it. |
| `min_display_duration`? | number | How many seconds it is shown at least. |
| `max_display_duration`? | number | How many seconds it is shown at most. |
| `is_recommended`? | true or false | It is a recommendation, nobody has paid for it. |
| `can_be_reported`? | true or false | It can be reported. |
| `media_type`? | text | `photo`, `live_photo`, `video` or `animation`. |
| `photo`? | list of [PhotoSize](media.md#photosize) | The photo in all its sizes. |
| `live_photo`? | [LivePhoto](media.md#livephoto) | A photo that moves. |
| `video`? | [Video](media.md#video) | The video. |
| `animation`? | [Animation](media.md#animation) | The GIF. |
| `document`? | [Document](media.md#document) | The same as a file. |
| `has_media_spoiler`? | true or false | It is covered until it is tapped. |
{: .fields }

**Part of** [SponsoredMessages](#sponsoredmessages)

## SponsoredReport

What came out of reporting an advertisement.

| Field | Type | Meaning |
|---|---|---|
| `status` | text | `reported`, `option_required` or `ads_hidden` (you see none any more) |
| `title`? | text | The question, for `option_required`. |
| `options`? | list of [ReportOption](#reportoption) | The answers to choose from. |
{: .fields }

**Answer of** [`reportSponsoredMessage`](../user-methods.md#newsfeed-and-advertisements)

```json
{
  "status": "reported"
}
```

## ReportOption

One answer.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `reportSponsoredMessage` as `option_id`. |
| `text` | text | What it says. |
{: .fields }

**Part of** [SponsoredReport](#sponsoredreport)

## MessageEffect

An animation that can be sent with a message.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number, for `message_effect_id`. |
| `emoji` | text | The emoji it stands for. |
| `is_premium` | true or false | Only with Telegram Premium. |
| `static_icon`? | [Sticker](media.md#sticker) | A small picture of it. |
| `sticker`? | [Sticker](media.md#sticker) | The sticker. |
| `animation`? | [Sticker](media.md#sticker) | The animation. |
{: .fields }

**Answer of** [`getAvailableEffects`](../user-methods.md#people-and-messages) (a list)

```json
{
  "id": "5104841245755180586",
  "emoji": "👍",
  "is_premium": false
}
```

## ProfileAudios

The music in a profile.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many pieces there are. |
| `audios` | list of [Audio](media.md#audio) | This page. |
{: .fields }

**Answer of** [`getUserProfileAudios`](../user-methods.md#people-and-messages)

```json
{
  "total_count": 128,
  "audios": [{"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "duration": 12}]
}
```

## ViewCount

How often a post was seen.

| Field | Type | Meaning |
|---|---|---|
| `views`? | number | How often it was seen. |
| `forwards`? | number | How often it was forwarded. |
| `reply_count`? | number | How many comments it has. |
{: .fields }

**Answer of** [`viewMessages`](../user-methods.md#people-and-messages) (a list)

```json
{

}
```

