---
title: People and chats
description: "Who you write with, and the lists of them: User, Chat, ChatPhoto, Birthdate, ChatLocation, GiftTypes, …"
parent: Types
nav_order: 4
generated: true
---

# People and chats

Who you write with, and the lists of them. A `?` means: the field is only there if there is something to say.

* [User](#user)
* [Chat](#chat)
* [ChatPhoto](#chatphoto)
* [Birthdate](#birthdate)
* [ChatLocation](#chatlocation)
* [GiftTypes](#gifttypes)
* [ChatInfo](#chatinfo)
* [Chats](#chats)
* [ChatFolder](#chatfolder)
* [FoundChats](#foundchats)
* [SimilarChats](#similarchats)
* [JoinedChat](#joinedchat)
* [InviteLinkInfo](#invitelinkinfo)
* [Peer](#peer)
* [SendAsChat](#sendaschat)
* [ImportedContacts](#importedcontacts)
* [BlockedUsers](#blockedusers)
* [Blocked](#blocked)
* [UserProfilePhotos](#userprofilephotos)
{: .names }

## User

A person or a bot.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | The number of the account. It never changes |
| `is_bot` | true or false | It is a bot |
| `first_name` | text | First name. Empty for deleted accounts |
| `last_name`? | text | Last name |
| `username`? | text | The name in `t.me/name`, without `@` |
| `language_code`? | text | The language of the app |
| `is_premium`? | true or false | Has Telegram Premium |
{: .fields }

**Only from getUsers, getContacts, addContact and importContacts**

| Field | Type | Meaning |
|---|---|---|
| `status`? | text | `online`, `offline`, `recently`, `last_week`, `last_month` or `long_ago`. Not for bots |
| `last_online_date`? | number | When they were last here, for `offline` |
| `next_offline_date`? | number | Until when they count as online, for `online` |
| `phone_number`? | text | The phone number, if you may see it |
| `is_contact`? | true or false | In your contacts |
| `is_mutual_contact`? | true or false | You are in their contacts too |
| `is_close_friend`? | true or false | One of your close friends |
| `is_deleted`? | true or false | The account was deleted |
| `is_verified`? | true or false | Checked by Telegram, with the blue mark |
| `is_restricted`? | true or false | Restricted by Telegram |
| `is_scam`? | true or false | Many have reported it as a fraud |
| `is_fake`? | true or false | Many have reported it as somebody else |
| `is_support`? | true or false | Belongs to the support of Telegram |
{: .fields }

**Only from getMe**

| Field | Type | Meaning |
|---|---|---|
| `can_join_groups`? | true or false | This and all that follow are always the same. They are there because libraries for bots look for them |
| `can_read_all_group_messages`? | true or false | Always `true` |
| `supports_inline_queries`? | true or false | Always `false` |
| `supports_guest_queries`? | true or false | Always `false` |
| `supports_join_request_queries`? | true or false | Always `false` |
| `needs_inline_query_location`? | true or false | Always `false` |
| `can_connect_to_business`? | true or false | Always `false` |
| `can_manage_bots`? | true or false | Always `false` |
| `has_main_web_app`? | true or false | Always `false` |
| `has_topics_enabled`? | true or false | Always `false` |
| `has_topic_sidebar`? | true or false | Always `false` |
| `allows_users_to_create_topics`? | true or false | Always `false` |
{: .fields }

**Answer of** [`getMe`](../bot-methods.md#sending-files-and-updates), [`getUsers`](../user-methods.md#people-and-messages) (a list), [`getContacts`](../user-methods.md#chats-history-and-members) (a list), [`addContact`](../user-methods.md#chats-history-and-members)

**Part of** [Message](messages.md#message), [MessageEntity](messages.md#messageentity), [Origin](messages.md#origin), [GivenReaction](messages.md#givenreaction), [MessageViewer](messages.md#messageviewer), [ChecklistTask](media.md#checklisttask), [SendAsChat](#sendaschat), [ImportedContacts](#importedcontacts), [Blocked](#blocked), [ChatMember](members.md#chatmember), [ChatInviteLink](members.md#chatinvitelink), [InviteLinkMember](members.md#invitelinkmember), [JoinRequest](members.md#joinrequest), [ChatEvent](members.md#chatevent), [ChatBoostSource](members.md#chatboostsource), [Story](stories.md#story), [StoryViewer](stories.md#storyviewer), [Album](updates.md#album), [MessageReaction](updates.md#messagereaction), [ChatAction](updates.md#chataction), [ChatJoinRequest](updates.md#chatjoinrequest), [UserStatus](updates.md#userstatus), [UserUpdated](updates.md#userupdated), [UserBlocked](updates.md#userblocked), [Call](updates.md#call)

```json
{
  "id": 1234567,
  "is_bot": false,
  "first_name": "Anna",
  "last_name": "Smith",
  "username": "anna"
}
```

## Chat

A chat with a person, a group, a supergroup or a channel.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number, for `chat_id`. People have positive numbers, everything else negative ones |
| `type` | text | `private`, `group`, `supergroup` or `channel` |
| `title`? | text | The name of a group or channel |
| `username`? | text | The name in `t.me/name`, without `@` |
| `first_name`? | text | First name of the person |
| `last_name`? | text | Last name of the person |
| `is_forum`? | true or false | It has topics |
| `member_count`? | number | How many members it has. Only from `getChat` and `getSimilarChats` |
| `missing_user_ids`? | list of numbers | Who could not be added because of their privacy settings. Only from `createGroup` |
{: .fields }

**Only from getChat**

| Field | Type | Meaning |
|---|---|---|
| `photo`? | [ChatPhoto](#chatphoto) | The photo |
| `active_usernames`? | list of texts | All names it has in `t.me/name` |
| `pinned_message`? | [Message](messages.md#message) | The pinned message |
| `message_auto_delete_time`? | number | Messages are deleted after this many seconds |
| `max_reaction_count`? | number | How many different reactions a message can have |
| `paid_message_star_count`? | number | How many Telegram Stars a message costs |
| `accepted_gift_types`? | [GiftTypes](#gifttypes) | Which gifts it takes |
| `accent_color_id`? | number | Number of the colour of the name |
| `background_custom_emoji_id`? | text | The custom emoji behind answers and links |
| `profile_accent_color_id`? | number | Number of the colour of the profile |
| `profile_background_custom_emoji_id`? | text | The custom emoji behind the profile |
| `emoji_status_custom_emoji_id`? | text | The custom emoji behind the name |
| `emoji_status_expiration_date`? | number | How long that emoji stays there |
{: .fields }

**Only from getChat, for a person**

| Field | Type | Meaning |
|---|---|---|
| `bio`? | text | What they write about themselves |
| `phone_number`? | text | The phone number, if you may see it |
| `is_contact`? | true or false | In your contacts |
| `is_blocked`? | true or false | You have blocked them |
| `common_chat_count`? | number | How many groups you have in common |
| `birthdate`? | [Birthdate](#birthdate) | The birthday |
| `personal_chat`? | [Chat](#chat) | The channel in the profile |
| `has_private_forwards`? | true or false | Forwarded messages do not lead to the profile |
| `has_restricted_voice_and_video_messages`? | true or false | Does not take voice and video messages |
{: .fields }

**Only from getChat, for a group or channel**

| Field | Type | Meaning |
|---|---|---|
| `description`? | text | The description |
| `invite_link`? | text | The invite link, for administrators |
| `online_count`? | number | How many members are online |
| `permissions`? | [ChatPermissions](members.md#chatpermissions) | What members may do |
| `available_reactions`? | list of [ReactionType](messages.md#reactiontype) | The reactions that are allowed, empty for none. Missing if all are |
| `slow_mode_delay`? | number | Seconds between two messages of the same member |
| `linked_chat_id`? | number | The discussion group of the channel, or the channel of the group |
| `location`? | [ChatLocation](#chatlocation) | The place it belongs to |
| `pending_join_request_count`? | number | How many people wait to be let in |
| `sticker_set_name`? | text | The stickers of the group |
| `custom_emoji_sticker_set_name`? | text | The custom emoji of the group |
| `can_set_sticker_set`? | true or false | You may change the stickers of the group |
| `unrestrict_boost_count`? | number | With this many boosts a member is free of slow mode and permissions |
| `join_to_send_messages`? | true or false | Only members can write |
| `join_by_request`? | true or false | An administrator has to let people in |
| `has_protected_content`? | true or false | Nothing can be forwarded or saved |
| `has_hidden_members`? | true or false | Only administrators see the members |
| `has_visible_history`? | true or false | New members can read older messages |
| `has_aggressive_anti_spam_enabled`? | true or false | Telegram removes spam strictly |
| `can_send_paid_media`? | true or false | Media that costs Telegram Stars can be sent |
{: .fields }

**Answer of** [`getTopChats`](../user-methods.md#chats-history-and-members) (a list), [`getChat`](../bot-methods.md#everything-else), [`createGroup`](../user-methods.md#chats-history-and-members), [`createSupergroup`](../user-methods.md#chats-history-and-members), [`createChannel`](../user-methods.md#chats-history-and-members), [`getCommonChats`](../user-methods.md#chats-history-and-members) (a list)

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [Origin](messages.md#origin), [StoryLink](messages.md#storylink), [GivenReaction](messages.md#givenreaction), [ChecklistTask](media.md#checklisttask), [ChatInfo](#chatinfo), [ChatFolder](#chatfolder), [FoundChats](#foundchats), [SimilarChats](#similarchats), [JoinedChat](#joinedchat), [InviteLinkInfo](#invitelinkinfo), [Peer](#peer), [SendAsChat](#sendaschat), [Blocked](#blocked), [ChatMember](members.md#chatmember), [Story](stories.md#story), [ChatStories](stories.md#chatstories), [StoryViewer](stories.md#storyviewer), [Privacy](account.md#privacy), [DeletedMessages](updates.md#deletedmessages), [Album](updates.md#album), [MessageReaction](updates.md#messagereaction), [MessageReactionCount](updates.md#messagereactioncount), [MessageViews](updates.md#messageviews), [MessagesRead](updates.md#messagesread), [PinnedMessages](updates.md#pinnedmessages), [ChatAction](updates.md#chataction), [ChatJoinRequest](updates.md#chatjoinrequest), [ChatUpdated](updates.md#chatupdated), [DraftMessage](updates.md#draftmessage), [UserBlocked](updates.md#userblocked), [VideoChat](updates.md#videochat)

```json
{
  "id": -1001234567890,
  "type": "supergroup",
  "title": "Team",
  "username": "team_room"
}
```

## ChatPhoto

The photo of a chat, in two sizes.

| Field | Type | Meaning |
|---|---|---|
| `small_file_id` | text | Downloads it with 160 x 160 pixels |
| `small_file_unique_id` | text | Always the same for the same file |
| `big_file_id` | text | Downloads it with 640 x 640 pixels |
| `big_file_unique_id` | text | Always the same for the same file |
{: .fields }

**Part of** [Chat](#chat)

## Birthdate

A birthday.

| Field | Type | Meaning |
|---|---|---|
| `day` | number | The day |
| `month` | number | The month |
| `year`? | number | The year, if it is shown |
{: .fields }

**Part of** [Chat](#chat)

## ChatLocation

The place a group belongs to.

| Field | Type | Meaning |
|---|---|---|
| `location` | [Location](media.md#location) | Where it is |
| `address` | text | Its address |
{: .fields }

**Part of** [Chat](#chat)

## GiftTypes

Which gifts somebody takes.

| Field | Type | Meaning |
|---|---|---|
| `unlimited_gifts` | true or false | Gifts everybody can buy |
| `limited_gifts` | true or false | Gifts of which there are only some |
| `unique_gifts` | true or false | Gifts that exist only once |
| `premium_subscription` | true or false | Telegram Premium |
| `gifts_from_channels` | true or false | Gifts from channels |
{: .fields }

**Part of** [Chat](#chat)

## ChatInfo

One line of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](#chat) | The chat |
| `last_message`? | [Message](messages.md#message) | The newest message |
| `unread_count` | number | How many messages are not read |
| `unread_mention_count` | number | How many of them mention this account |
| `last_read_message_id` | number | Up to here this account has read |
| `last_read_outgoing_message_id` | number | Up to here the others have read |
| `is_pinned` | true or false | Pinned to the top |
| `is_muted` | true or false | Without notifications |
| `is_marked_as_unread` | true or false | Marked as unread by hand |
{: .fields }

**Part of** [Chats](#chats)

## Chats

A page of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether |
| `chats` | list of [ChatInfo](#chatinfo) | This page |
| `next_offset`? | text | Give this as `offset` to get the next page. Missing at the end |
{: .fields }

**Answer of** [`getChats`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "chats": [
    {"chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "unread_count": 3, "unread_mention_count": 0, "last_read_message_id": 39, "last_read_outgoing_message_id": 41, "is_pinned": false, "is_muted": false, "is_marked_as_unread": false}
  ],
  "next_offset": "1798416000_42_-1001234567890"
}
```

## ChatFolder

A folder of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `folder_id` | number | Its number |
| `name` | text | Its name |
| `is_shared` | true or false | It came from a link or was shared with one |
| `icon_emoji`? | text | The emoji of its icon |
| `color`? | number | Number of its colour |
| `pinned_chats` | list of [Chat](#chat) | Pinned to its top |
| `included_chats` | list of [Chat](#chat) | Always in it |
| `excluded_chats` | list of [Chat](#chat) | Never in it |
| `include_contacts` | true or false | All chats with contacts |
| `include_non_contacts` | true or false | All chats with other people |
| `include_groups` | true or false | All groups |
| `include_channels` | true or false | All channels |
| `include_bots` | true or false | All bots |
| `exclude_muted` | true or false | Without those that are muted |
| `exclude_read` | true or false | Without those that have nothing new |
| `exclude_archived` | true or false | Without those in the archive |
{: .fields }

**Answer of** [`getChatFolders`](../user-methods.md#folders-of-the-chat-list) (a list), [`createChatFolder`](../user-methods.md#folders-of-the-chat-list), [`editChatFolder`](../user-methods.md#folders-of-the-chat-list), [`addChatsToFolder`](../user-methods.md#folders-of-the-chat-list), [`removeChatsFromFolder`](../user-methods.md#folders-of-the-chat-list)

```json
{
  "folder_id": 2,
  "name": "Work",
  "is_shared": false,
  "pinned_chats": [],
  "included_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "excluded_chats": [],
  "include_contacts": false,
  "include_non_contacts": false,
  "include_groups": false,
  "include_channels": false,
  "include_bots": false,
  "exclude_muted": false,
  "exclude_read": false,
  "exclude_archived": false
}
```

## FoundChats

What a search for chats has found.

| Field | Type | Meaning |
|---|---|---|
| `my_chats` | list of [Chat](#chat) | Those this account already knows |
| `chats` | list of [Chat](#chat) | All others that are public |
{: .fields }

**Answer of** [`searchChats`](../user-methods.md#chats-history-and-members)

```json
{
  "my_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## SimilarChats

Channels with similar readers.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are. Without Telegram Premium not all are named |
| `chats` | list of [Chat](#chat) | The channels |
{: .fields }

**Answer of** [`getSimilarChats`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## JoinedChat

What came out of joining.

| Field | Type | Meaning |
|---|---|---|
| `status` | text | `joined`, or `requested` if an administrator has to agree first |
| `chat`? | [Chat](#chat) | The chat, for `joined` |
{: .fields }

**Answer of** [`joinChat`](../user-methods.md#chats-history-and-members)

```json
{
  "status": "joined",
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}
}
```

## InviteLinkInfo

What is behind an invite link.

| Field | Type | Meaning |
|---|---|---|
| `is_member` | true or false | This account is in it already |
| `chat`? | [Chat](#chat) | The chat, if this account can see it already |
{: .fields }

**Only if this account cannot see it yet**

| Field | Type | Meaning |
|---|---|---|
| `title`? | text | Its name |
| `type`? | text | `group`, `supergroup` or `channel` |
| `member_count`? | number | How many members it has |
| `description`? | text | Its description |
| `creates_join_request`? | true or false | An administrator has to agree |
{: .fields }

**Answer of** [`getInviteLinkInfo`](../user-methods.md#chats-history-and-members)

```json
{
  "is_member": false,
  "title": "Team",
  "type": "supergroup",
  "member_count": 128,
  "creates_join_request": false
}
```

## Peer

A person or chat with everything the [raw methods](../raw.md) need.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](#chat) | Who it is |
| `access_hash`? | text | The key to it, only good for this account. As text, because many languages cannot hold such a large number. See [Access hashes](../access-hashes.md) |
| `input_peer` | object | The same in the way raw methods take it |
{: .fields }

**Answer of** [`resolvePeer`](../user-methods.md#people-and-messages)

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "access_hash": "7162534152436475869",
  "input_peer": {"_": "inputPeerChannel", "channel_id": 1234567890, "access_hash": 7162534152436475869}
}
```

## SendAsChat

Somebody in whose name this account can write in a chat.

| Field | Type | Meaning |
|---|---|---|
| `user`? | [User](#user) | This account itself |
| `chat`? | [Chat](#chat) | A channel or the group |
| `needs_premium` | true or false | Only with Telegram Premium |
{: .fields }

**Answer of** [`getSendAsChats`](../user-methods.md#chat-list-and-settings-of-a-chat) (a list)

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "needs_premium": false
}
```

## ImportedContacts

What came out of adding phone numbers.

| Field | Type | Meaning |
|---|---|---|
| `users` | list of [User](#user) | Who was found and is now in the contacts |
| `not_found` | list of texts | Numbers without an account, or that cannot be found by number |
| `try_later` | list of texts | Numbers Telegram wants to look at later. Send them again in a few hours |
{: .fields }

**Answer of** [`importContacts`](../user-methods.md#chats-history-and-members)

```json
{
  "users": [{"id": 1234567, "is_bot": false, "first_name": "Anna"}],
  "not_found": ["15551234567"],
  "try_later": []
}
```

## BlockedUsers

A page of everybody this account has blocked.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether |
| `blocked` | list of [Blocked](#blocked) | This page |
{: .fields }

**Answer of** [`getBlockedUsers`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "blocked": [{"date": 1798416000, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}]
}
```

## Blocked

Somebody this account has blocked.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When |
| `user`? | [User](#user) | Who, if it is a person or a bot |
| `chat`? | [Chat](#chat) | Who, if it is a channel or a group |
{: .fields }

**Part of** [BlockedUsers](#blockedusers)

## UserProfilePhotos

The profile photos of somebody.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether |
| `photos` | list of lists of [PhotoSize](media.md#photosize) | The photos, each in all its sizes |
{: .fields }

**Answer of** [`getUserProfilePhotos`](../bot-methods.md#everything-else)

```json
{
  "total_count": 128,
  "photos": [[{"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "width": 1280, "height": 720}]]
}
```

