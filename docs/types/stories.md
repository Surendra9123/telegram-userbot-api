---
title: Stories
description: "Stories of this account and of others: Story, StoryLimit, StealthMode, ChatStories, ActiveStories, StoryViewers, …"
parent: Types
nav_order: 6
generated: true
---

# Stories

Stories of this account and of others. A `?` means: the field is only there if there is something to say.

* [Story](#story)
* [StoryLimit](#storylimit)
* [StealthMode](#stealthmode)
* [ChatStories](#chatstories)
* [ActiveStories](#activestories)
* [StoryViewers](#storyviewers)
* [StoryViewer](#storyviewer)
{: .names }

## Story

A story.

| Field | Type | Meaning |
|---|---|---|
| `story_id` | number | Its number. Every person and channel counts for itself. |
| `chat` | [Chat](chats.md#chat) | Whose story it is. |
| `date`? | number | When it was posted. |
| `expire_date`? | number | When it ends. |
| `from`? | [User](chats.md#user) | Who has posted it, in a channel or group. |
| `sender_chat`? | [Chat](chats.md#chat) | The same, if it was a channel. |
| `outgoing`? | true or false | It is from this account. |
{: .fields }

**What is in it**

| Field | Type | Meaning |
|---|---|---|
| `media_type`? | text | `photo` or `video`. |
| `photo`? | list of [PhotoSize](media.md#photosize) | The photo in all its sizes. |
| `video`? | [Video](media.md#video) | The video. |
| `caption`? | text | The text. |
| `caption_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in the text. |
{: .fields }

**State**

| Field | Type | Meaning |
|---|---|---|
| `is_deleted`? | true or false | It was deleted. Then only the number is known. |
| `is_skipped`? | true or false | Telegram has not sent what is in it. `getStories` gets it. |
| `is_pinned`? | true or false | It stays in the profile. |
| `is_edited`? | true or false | It was changed. |
| `is_for_close_friends`? | true or false | Only close friends see it. |
| `has_protected_content`? | true or false | It cannot be forwarded or saved. |
| `views`? | number | How often it was seen. |
| `forwards`? | number | How often it was forwarded. |
| `reaction_count`? | number | How many reactions it has. |
| `reactions`? | list of [ReactionCount](messages.md#reactioncount) | The reactions. |
| `my_reaction`? | [ReactionType](messages.md#reactiontype) | The reaction of this account. |
{: .fields }

**Answer of** [`sendStory`](../user-methods.md#stories), [`editStory`](../user-methods.md#stories), [`getStories`](../user-methods.md#stories) (a list), [`postStory`](../bots.md#business-accounts), [`repostStory`](../bots.md#business-accounts)

**Update** `story`

**Part of** [ChatStories](#chatstories)

```json
{
  "story_id": 7,
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "date": 1798416000,
  "expire_date": 1798502400,
  "media_type": "photo",
  "caption": "Good morning"
}
```

## StoryLimit

How many stories can still be posted.

| Field | Type | Meaning |
|---|---|---|
| `remaining_count` | number | How many. |
{: .fields }

**Answer of** [`getStoryLimit`](../user-methods.md#stories)

```json
{
  "remaining_count": 2
}
```

## StealthMode

Stories can be watched without being seen.

| Field | Type | Meaning |
|---|---|---|
| `active_until_date`? | number | Until when that works. |
| `cooldown_until_date`? | number | Before this date it cannot be switched on again. |
{: .fields }

**Answer of** [`setStoryStealthMode`](../user-methods.md#stories)

```json
{

}
```

## ChatStories

The stories of a person or channel.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Whose stories they are. |
| `stories` | list of [Story](#story) | The stories. |
| `total_count`? | number | How many there are altogether. Not in `getActiveStories`. |
| `last_read_story_id`? | number | Up to here this account has seen them. Only for those that are active. |
{: .fields }

**Answer of** [`getChatStories`](../user-methods.md#stories)

**Part of** [ActiveStories](#activestories)

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "stories": [{"story_id": 7, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "date": 1798416000, "media_type": "photo"}],
  "total_count": 128
}
```

## ActiveStories

The stories of everybody this account follows.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many people and channels have stories. |
| `chats` | list of [ChatStories](#chatstories) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getActiveStories`](../user-methods.md#stories)

```json
{
  "total_count": 128,
  "chats": [
    {"chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "stories": [{"story_id": 7, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "date": 1798416000, "media_type": "photo"}]}
  ]
}
```

## StoryViewers

Who has seen a story of this account.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many are in the list. |
| `views` | number | How often it was seen. |
| `forwards` | number | How often it was forwarded. |
| `reaction_count` | number | How many reactions it has. |
| `viewers` | list of [StoryViewer](#storyviewer) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getStoryViewers`](../user-methods.md#stories)

```json
{
  "total_count": 128,
  "views": 1520,
  "forwards": 14,
  "reaction_count": 31,
  "viewers": [{"date": 1798416000, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "reaction": {"type": "emoji", "emoji": "👍"}}]
}
```

## StoryViewer

Somebody who has seen, forwarded or reposted a story.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When. |
| `user`? | [User](chats.md#user) | Who, if it was a person. |
| `chat`? | [Chat](chats.md#chat) | Where it was forwarded or reposted to. |
| `reaction`? | [ReactionType](messages.md#reactiontype) | The reaction. |
| `forward_message_id`? | number | Number of the message with the story. |
| `repost_story_id`? | number | Number of the new story. |
{: .fields }

**Part of** [StoryViewers](#storyviewers)

