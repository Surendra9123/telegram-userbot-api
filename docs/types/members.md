---
title: Managing chats
description: "Members, rights, invite links, topics and what administrators have done: ChatMember, ChatAdministratorRights, ChatPermissions, ChatMembers, MissingUsers, ChatInviteLink, …"
parent: Types
nav_order: 5
generated: true
---

# Managing chats

Members, rights, invite links, topics and what administrators have done. A `?` means: the field is only there if there is something to say.

* [ChatMember](#chatmember)
* [ChatAdministratorRights](#chatadministratorrights)
* [ChatPermissions](#chatpermissions)
* [ChatMembers](#chatmembers)
* [MissingUsers](#missingusers)
* [ChatInviteLink](#chatinvitelink)
* [ChatInviteLinks](#chatinvitelinks)
* [InviteLinkMembers](#invitelinkmembers)
* [InviteLinkMember](#invitelinkmember)
* [JoinRequests](#joinrequests)
* [JoinRequest](#joinrequest)
* [ForumTopic](#forumtopic)
* [ForumTopics](#forumtopics)
* [DirectMessagesTopic](#directmessagestopic)
* [DirectMessagesTopics](#directmessagestopics)
* [LinkOwner](#linkowner)
* [FolderLink](#folderlink)
* [FolderLinkInfo](#folderlinkinfo)
* [ChatSettings](#chatsettings)
* [ShareBackdrops](#sharebackdrops)
* [ShareBackdrop](#sharebackdrop)
* [ChatEvents](#chatevents)
* [ChatEvent](#chatevent)
* [UserChatBoosts](#userchatboosts)
* [ChatBoost](#chatboost)
* [ChatBoostSource](#chatboostsource)
* [BoostSlot](#boostslot)
* [ChatBoostStatus](#chatbooststatus)
* [StartedVideoChat](#startedvideochat)
* [VideoChatMembers](#videochatmembers)
* [VideoChatMember](#videochatmember)
{: .names }

## ChatMember

Somebody in a chat, and what they may do.

| Field | Type | Meaning |
|---|---|---|
| `status` | text | `creator`, `administrator`, `member`, `restricted`, `left` or `kicked`. |
| `user`? | [User](chats.md#user) | Who, if it is a person or a bot. |
| `chat`? | [Chat](chats.md#chat) | Who, if it is a channel. |
| `custom_title`? | text | What is written next to the name, for `creator` and `administrator`. |
| `tag`? | text | What is written next to the name, for all others. |
| `is_anonymous`? | true or false | Writes in the name of the group. |
| `until_date`? | number | For `kicked` and `restricted`: when that ends, 0 for never. For `member`: until when the subscription is paid. |
| `is_member`? | true or false | Is in the chat now, for `restricted`. |
| `joined_date`? | number | Since when they are there, or since when they are banned. |
| `invited_by`? | [User](chats.md#user) | Who has invited them. |
| `promoted_by`? | [User](chats.md#user) | Who has made them an administrator. |
| `restricted_by`? | [User](chats.md#user) | Who has restricted or banned them. |
{: .fields }

**Only for an administrator**

| Field | Type | Meaning |
|---|---|---|
| `can_be_edited`? | true or false | You may change these rights. |
| `can_manage_chat`? | true or false | Sees the event log, hidden members and more. Every administrator can do that. |
| `can_change_info`? | true or false | Name, photo and settings. |
| `can_delete_messages`? | true or false | Delete messages of others. |
| `can_invite_users`? | true or false | Invite people. |
| `can_restrict_members`? | true or false | Restrict and ban people. |
| `can_promote_members`? | true or false | Make others administrators. |
| `can_manage_video_chats`? | true or false | Start and end video chats. |
| `can_post_stories`? | true or false | Post stories. |
| `can_edit_stories`? | true or false | Change stories of others. |
| `can_delete_stories`? | true or false | Delete stories of others. |
| `can_send_welcome_messages`? | true or false | Send welcome messages. |
| `can_pin_messages`? | true or false | Pin messages, in groups. |
| `can_manage_topics`? | true or false | Open, change and close topics, in groups. |
| `can_manage_tags`? | true or false | Change the tags of members, in groups. |
| `can_post_messages`? | true or false | Write posts, in channels. |
| `can_edit_messages`? | true or false | Change posts of others, in channels. |
| `can_manage_direct_messages`? | true or false | Answer messages to the channel, in channels. |
{: .fields }

**Only for somebody restricted**

| Field | Type | Meaning |
|---|---|---|
| `can_send_messages`? | true or false | This and all that follow as in [ChatPermissions](#chatpermissions) |
| `can_send_audios`? | true or false | Music. |
| `can_send_documents`? | true or false | Files. |
| `can_send_photos`? | true or false | Photos. |
| `can_send_videos`? | true or false | Videos. |
| `can_send_video_notes`? | true or false | Video messages. |
| `can_send_voice_notes`? | true or false | Voice messages. |
| `can_send_polls`? | true or false | Polls and checklists. |
| `can_send_other_messages`? | true or false | Stickers, GIFs, games and inline bots. |
| `can_add_web_page_previews`? | true or false | Previews of links. |
| `can_react_to_messages`? | true or false | Reactions. |
| `can_edit_tag`? | true or false | Change the own tag. |
{: .fields }

**Answer of** [`getChatMember`](../bot-methods.md#everything-else), [`getChatAdministrators`](../bot-methods.md#everything-else) (a list)

**Part of** [ChatMembers](#chatmembers), [ChatEvent](#chatevent), [ChatMemberUpdated](updates.md#chatmemberupdated)

```json
{
  "status": "administrator",
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "custom_title": "Founder"
}
```

## ChatAdministratorRights

What an administrator may do.

| Field | Type | Meaning |
|---|---|---|
| `is_anonymous` | true or false | Write in the name of the group. |
| `can_manage_chat` | true or false | See the event log, hidden members and more. |
| `can_change_info` | true or false | Name, photo and settings. |
| `can_delete_messages` | true or false | Delete messages of others. |
| `can_invite_users` | true or false | Invite people. |
| `can_restrict_members` | true or false | Restrict and ban people. |
| `can_promote_members` | true or false | Make others administrators. |
| `can_manage_video_chats` | true or false | Start and end video chats. |
| `can_post_stories` | true or false | Post stories. |
| `can_edit_stories` | true or false | Change stories of others. |
| `can_delete_stories` | true or false | Delete stories of others. |
| `can_send_welcome_messages` | true or false | Send welcome messages. |
| `can_pin_messages`? | true or false | Pin messages, in groups. |
| `can_manage_topics`? | true or false | Open, change and close topics, in groups. |
| `can_manage_tags`? | true or false | Change the tags of members, in groups. |
| `can_post_messages`? | true or false | Write posts, in channels. |
| `can_edit_messages`? | true or false | Change posts of others, in channels. |
| `can_manage_direct_messages`? | true or false | Answer messages to the channel, in channels. |
{: .fields }

**Answer of** [`getMyDefaultAdministratorRights`](../bots.md#commands-and-profile)

**Part of** [Chat](chats.md#chat)

```json
{
  "is_anonymous": true,
  "can_manage_chat": false,
  "can_change_info": false,
  "can_delete_messages": false,
  "can_invite_users": false,
  "can_restrict_members": false,
  "can_promote_members": false,
  "can_manage_video_chats": false,
  "can_post_stories": false,
  "can_edit_stories": false,
  "can_delete_stories": false,
  "can_send_welcome_messages": false
}
```

## ChatPermissions

What members of a group may do.

| Field | Type | Meaning |
|---|---|---|
| `can_send_messages` | true or false | Text, contacts and places. |
| `can_send_audios` | true or false | Music. |
| `can_send_documents` | true or false | Files. |
| `can_send_photos` | true or false | Photos. |
| `can_send_videos` | true or false | Videos. |
| `can_send_video_notes` | true or false | Video messages. |
| `can_send_voice_notes` | true or false | Voice messages. |
| `can_send_polls` | true or false | Polls and checklists. |
| `can_send_other_messages` | true or false | Stickers, GIFs, games and inline bots. |
| `can_add_web_page_previews` | true or false | Previews of links. |
| `can_react_to_messages` | true or false | Reactions. |
| `can_edit_tag` | true or false | Change the own tag. |
| `can_change_info` | true or false | Name, photo and settings of the group. |
| `can_invite_users` | true or false | Invite people. |
| `can_pin_messages` | true or false | Pin messages. |
| `can_manage_topics` | true or false | Open topics. |
{: .fields }

**Part of** [Chat](chats.md#chat), [ChatEvent](#chatevent)

## ChatMembers

A page of the members of a chat.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `members` | list of [ChatMember](#chatmember) | This page. |
{: .fields }

**Answer of** [`getChatMembers`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "members": [{"status": "administrator", "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}]
}
```

## MissingUsers

Who could not be added.

| Field | Type | Meaning |
|---|---|---|
| `missing_user_ids` | list of numbers | Their numbers. Their privacy settings do not allow it. Empty if everybody was added. |
{: .fields }

**Answer of** [`addChatMembers`](../user-methods.md#chats-history-and-members)

```json
{
  "missing_user_ids": [1234567]
}
```

## ChatInviteLink

An invite link.

| Field | Type | Meaning |
|---|---|---|
| `invite_link` | text | The link. If somebody else made it, the end may be missing. |
| `creator` | [User](chats.md#user) | Who has made it. |
| `creates_join_request` | true or false | An administrator has to let people in. |
| `is_primary` | true or false | The one permanent link of the administrator. |
| `is_revoked` | true or false | It no longer works. |
| `name`? | text | Its name. |
| `expire_date`? | number | When it ends. |
| `member_limit`? | number | How many people can use it. |
| `member_count`? | number | How many people have used it. |
| `pending_join_request_count`? | number | How many people wait to be let in. |
| `subscription_period`? | number | For how many seconds the price is good. |
| `subscription_price`? | number | What it costs, in Telegram Stars. |
{: .fields }

**Answer of** [`createChatInviteLink`](../bot-methods.md#everything-else), [`editChatInviteLink`](../bot-methods.md#everything-else), [`createChatSubscriptionInviteLink`](../bot-methods.md#everything-else), [`editChatSubscriptionInviteLink`](../bot-methods.md#everything-else), [`revokeChatInviteLink`](../bot-methods.md#everything-else), [`getChatInviteLink`](../user-methods.md#manage-a-chat)

**Part of** [ChatInviteLinks](#chatinvitelinks), [ChatEvent](#chatevent), [ChatJoinRequest](updates.md#chatjoinrequest), [ChatMemberUpdated](updates.md#chatmemberupdated)

```json
{
  "invite_link": "https://t.me/+AbCdEfGhIjKlMnOp",
  "creator": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "creates_join_request": false,
  "is_primary": false,
  "is_revoked": false,
  "name": "Newsletter",
  "member_limit": 500,
  "member_count": 128
}
```

## ChatInviteLinks

The invite links of an administrator.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `invite_links` | list of [ChatInviteLink](#chatinvitelink) | This page. |
{: .fields }

**Answer of** [`getChatInviteLinks`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "invite_links": [
    {"invite_link": "https://t.me/+AbCdEfGhIjKlMnOp", "creator": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "creates_join_request": false, "is_primary": false, "is_revoked": false}
  ]
}
```

## InviteLinkMembers

Who has joined with an invite link.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `members` | list of [InviteLinkMember](#invitelinkmember) | This page. |
{: .fields }

**Answer of** [`getChatInviteLinkMembers`](../user-methods.md#manage-a-chat)

```json
{
  "total_count": 128,
  "members": [{"user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "date": 1798416000}]
}
```

## InviteLinkMember

Somebody who has joined with an invite link.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who. |
| `date` | number | When. |
| `bio`? | text | What they write about themselves. |
| `approved_by`? | [User](chats.md#user) | The administrator who let them in. |
{: .fields }

**Part of** [InviteLinkMembers](#invitelinkmembers)

## JoinRequests

Who wants to join a chat.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `requests` | list of [JoinRequest](#joinrequest) | This page. |
{: .fields }

**Answer of** [`getChatJoinRequests`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "requests": [{"user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "date": 1798416000, "bio": "Likes cats"}]
}
```

## JoinRequest

Somebody who wants to join a chat.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who. |
| `date` | number | Since when. |
| `bio`? | text | What they write about themselves. |
| `approved_by`? | [User](chats.md#user) | Who has agreed to it already. |
{: .fields }

**Part of** [JoinRequests](#joinrequests)

## ForumTopic

A topic of a forum.

| Field | Type | Meaning |
|---|---|---|
| `message_thread_id` | number | Its number, 1 for "General". |
| `name` | text | Its name. |
| `icon_color`? | number | Colour of the icon, as RGB. |
| `icon_custom_emoji_id`? | text | The custom emoji that is the icon. |
| `is_name_implicit`? | true or false | The name was not chosen by a person. |
{: .fields }

**Only from getForumTopics**

| Field | Type | Meaning |
|---|---|---|
| `date`? | number | When it was opened. |
| `last_message_id`? | number | Number of the newest message in it. |
| `unread_count`? | number | How many messages are not read. |
| `is_closed`? | true or false | Only administrators can write in it. |
| `is_hidden`? | true or false | "General" is not shown. |
| `is_pinned`? | true or false | Pinned to the top. |
{: .fields }

**Answer of** [`createForumTopic`](../bot-methods.md#everything-else), [`getForumTopicsById`](../user-methods.md#manage-a-chat) (a list)

**Part of** [ForumTopics](#forumtopics), [ChatEvent](#chatevent)

```json
{
  "message_thread_id": 17,
  "name": "Ideas",
  "icon_color": 7322096
}
```

## ForumTopics

A page of the topics of a forum.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `topics` | list of [ForumTopic](#forumtopic) | This page. |
{: .fields }

**Answer of** [`getForumTopics`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "topics": [{"message_thread_id": 17, "name": "Ideas"}]
}
```

## DirectMessagesTopic

Somebody who writes to a channel.

| Field | Type | Meaning |
|---|---|---|
| `topic_id` | number | Its number, for `getDirectMessagesTopicHistory`. |
| `user`? | [User](chats.md#user) | Who, if it is a person or a bot. |
| `chat`? | [Chat](chats.md#chat) | Who, if it is a channel. |
{: .fields }

**Only from getDirectMessagesTopics**

| Field | Type | Meaning |
|---|---|---|
| `last_message_id`? | number | Number of the newest message. |
| `last_message`? | [Message](messages.md#message) | The newest message. |
| `unread_count`? | number | How many messages are not read. |
| `unread_reaction_count`? | number | How many reactions are not seen. |
| `last_read_message_id`? | number | Up to here this account has read. |
| `last_read_outgoing_message_id`? | number | Up to here the others have read. |
| `is_marked_as_unread`? | true or false | Marked as unread by hand. |
| `is_pinned`? | true or false | Pinned to the top. |
| `can_send_unpaid_messages`? | true or false | Writes without paying. |
{: .fields }

**Part of** [Message](messages.md#message), [DirectMessagesTopics](#directmessagestopics)

## DirectMessagesTopics

A page of everybody who writes to a channel.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `topics` | list of [DirectMessagesTopic](#directmessagestopic) | This page. |
{: .fields }

**Answer of** [`getDirectMessagesTopics`](../user-methods.md#direct-messages-of-a-channel), [`getDirectMessagesTopicsById`](../user-methods.md#direct-messages-of-a-channel)

```json
{
  "total_count": 128,
  "topics": [{"topic_id": 1234567, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}]
}
```

## LinkOwner

An administrator who has made invite links.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Who. |
| `invite_link_count` | number | How many links work. |
| `revoked_invite_link_count` | number | How many no longer work. |
{: .fields }

**Answer of** [`getChatAdministratorsWithInviteLinks`](../user-methods.md#manage-a-chat) (a list)

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "invite_link_count": 3,
  "revoked_invite_link_count": 1
}
```

## FolderLink

A link to a folder with chats.

| Field | Type | Meaning |
|---|---|---|
| `invite_link` | text | The link. |
| `name` | text | Its name. |
| `chats` | list of [Chat](chats.md#chat) | The chats somebody gets with it. |
{: .fields }

**Answer of** [`createChatFolderInviteLink`](../user-methods.md#folders-of-the-chat-list), [`editChatFolderInviteLink`](../user-methods.md#folders-of-the-chat-list), [`getChatFolderInviteLinks`](../user-methods.md#folders-of-the-chat-list) (a list)

```json
{
  "invite_link": "https://t.me/+AbCdEfGhIjKlMnOp",
  "name": "Work",
  "chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## FolderLinkInfo

What is behind a link to a folder.

| Field | Type | Meaning |
|---|---|---|
| `name`? | text | The name of the folder. |
| `icon_emoji`? | text | The emoji of its icon. |
| `folder_id`? | number | Your folder, if you have it already. |
| `new_chats` | list of [Chat](chats.md#chat) | Chats you are not in. |
| `added_chats` | list of [Chat](chats.md#chat) | Chats of it you have already. |
{: .fields }

**Answer of** [`getChatFolderInviteLinkInfo`](../user-methods.md#folders-of-the-chat-list)

```json
{
  "name": "Work",
  "new_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "added_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## ChatSettings

What the app offers at the top of a chat with somebody new.

| Field | Type | Meaning |
|---|---|---|
| `can_report_spam`? | true or false | Report as spam. |
| `can_add_contact`? | true or false | Add as a contact. |
| `can_block_user`? | true or false | Block. |
| `can_share_phone_number`? | true or false | Give them your phone number. |
| `can_report_location`? | true or false | Report the place of the group as wrong. |
| `can_unarchive`? | true or false | Take it out of the archive, it was put there by itself. |
| `can_invite_members`? | true or false | Invite people. |
| `is_spam`? | true or false | Telegram thinks it is spam. |
| `needs_contacts_exception`? | true or false | The app asks whether they may see your phone number. |
| `distance`? | number | How many metres they are away, if they come from "people nearby". |
| `request_chat_title`? | text | You wanted to join this chat, that is why they write. |
| `request_date`? | number | When you wanted to join. |
| `is_request_from_channel`? | true or false | It was a channel. |
| `business_bot`? | [User](chats.md#user) | The bot that answers here for you. |
| `business_bot_manage_url`? | text | Where that bot can be set up. |
| `is_business_bot_paused`? | true or false | It is paused here. |
| `can_business_bot_reply`? | true or false | It may answer here. |
| `bot_inviter`? | [User](chats.md#user) | Who has added the bot. |
| `bot_owner`? | [User](chats.md#user) | Who the bot belongs to. |
| `paid_message_star_count`? | number | How many Telegram Stars they pay for a message. |
| `registration_month`? | text | When their account was made, such as `08.2024`. |
| `phone_country_code`? | text | The country of their phone number. |
| `last_name_change_date`? | number | When they changed the name. |
| `last_photo_change_date`? | number | When they changed the photo. |
{: .fields }

**Answer of** [`getChatSettings`](../user-methods.md#chat-list-and-settings-of-a-chat)

**Part of** [Chat](chats.md#chat)

```json
{

}
```

## ShareBackdrops

Colours for the picture with which a chat is shared.

| Field | Type | Meaning |
|---|---|---|
| `backdrops` | list of [ShareBackdrop](#sharebackdrop) | The colours. |
{: .fields }

**Answer of** [`getChatShareThemeBackdrops`](../user-methods.md#manage-a-chat)

```json
{
  "backdrops": [
    {"id": 3, "name": "Lavender", "colors": {"center_color": 7258622, "edge_color": 4362133, "symbol_color": 15792383, "text_color": 16777215}}
  ]
}
```

## ShareBackdrop

The colours of one background.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number. |
| `name` | text | Its name. |
| `colors` | [GiftColors](money.md#giftcolors) | The colours. |
{: .fields }

**Part of** [ShareBackdrops](#sharebackdrops)

## ChatEvents

What administrators and members have done, the newest first.

| Field | Type | Meaning |
|---|---|---|
| `events` | list of [ChatEvent](#chatevent) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getChatEventLog`](../user-methods.md#manage-a-chat)

```json
{
  "events": [
    {"event_id": "918273645546372819", "date": 1798416000, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}, "type": "change_title", "old_value": "Group", "new_value": "Team"}
  ]
}
```

## ChatEvent

One thing somebody has done in a chat. Which fields it has depends on `type`: what was there before begins with `old_`, what is there now with `new_`.

| Field | Type | Meaning |
|---|---|---|
| `event_id` | text | Its number. |
| `date` | number | When. |
| `user` | [User](chats.md#user) | Who has done it. |
| `type` | text | What it was, by Telegram's name: `change_title`, `delete_message`, `participant_toggle_ban`, `toggle_slow_mode`, …. |
{: .fields }

**Whom or what it is about**

| Field | Type | Meaning |
|---|---|---|
| `message`? | [Message](messages.md#message) | The message that was pinned, deleted or sent. |
| `old_message`? | [Message](messages.md#message) | The message before it was changed. |
| `new_message`? | [Message](messages.md#message) | The changed message. |
| `member`? | [ChatMember](#chatmember) | Who was invited. |
| `old_member`? | [ChatMember](#chatmember) | The rights before. |
| `new_member`? | [ChatMember](#chatmember) | The rights now. |
| `approved_by`? | [User](chats.md#user) | The administrator who let somebody in. |
| `invite_link`? | [ChatInviteLink](#chatinvitelink) | The invite link. |
| `old_invite_link`? | [ChatInviteLink](#chatinvitelink) | The invite link before. |
| `new_invite_link`? | [ChatInviteLink](#chatinvitelink) | The invite link now. |
| `topic`? | [ForumTopic](#forumtopic) | The topic, only name and number. |
| `old_topic`? | [ForumTopic](#forumtopic) | The topic before. |
| `new_topic`? | [ForumTopic](#forumtopic) | The topic now. |
{: .fields }

**What was set**

| Field | Type | Meaning |
|---|---|---|
| `old_value`? | any value | The text, number or yes/no before. |
| `new_value`? | any value | The text, number or yes/no now. |
| `old_permissions`? | [ChatPermissions](#chatpermissions) | What members could do. |
| `new_permissions`? | [ChatPermissions](#chatpermissions) | What members can do now. |
| `old_photo`? | list of [PhotoSize](media.md#photosize) | The photo before. |
| `new_photo`? | list of [PhotoSize](media.md#photosize) | The photo now. |
| `old_sticker_set_name`? | text | The stickers before, empty for none. |
| `new_sticker_set_name`? | text | The stickers now, empty for none. |
| `old_available_reactions`? | any value | The reactions before: a list of [ReactionType](messages.md#reactiontype), or `all`. |
| `new_available_reactions`? | any value | The reactions now. |
| `old_linked_chat_id`? | number | The linked chat before. |
| `new_linked_chat_id`? | number | The linked chat now. |
| `join_muted`? | true or false | Whoever joins a video chat is silent at first. |
| `via_chatlist`? | true or false | Joined through a shared folder. |
{: .fields }

**Part of** [ChatEvents](#chatevents)

## UserChatBoosts

The boosts somebody has given to a chat.

| Field | Type | Meaning |
|---|---|---|
| `boosts` | list of [ChatBoost](#chatboost) | The boosts. |
{: .fields }

**Answer of** [`getUserChatBoosts`](../bot-methods.md#everything-else)

```json
{
  "boosts": [{"boost_id": "5e1f…", "add_date": 1798416000, "expiration_date": 1801008000, "source": {"source": "premium"}}]
}
```

## ChatBoost

One boost.

| Field | Type | Meaning |
|---|---|---|
| `boost_id` | text | Its number. |
| `add_date` | number | Since when. |
| `expiration_date` | number | Until when. |
| `source` | [ChatBoostSource](#chatboostsource) | Where it comes from. |
{: .fields }

**Part of** [UserChatBoosts](#userchatboosts), [ChatBoostUpdated](updates.md#chatboostupdated)

## ChatBoostSource

Where a boost comes from.

| Field | Type | Meaning |
|---|---|---|
| `source` | text | `premium`, `gift_code` or `giveaway`. |
| `user`? | [User](chats.md#user) | Who has given it. |
| `giveaway_message_id`? | number | The message of the giveaway. |
| `prize_star_count`? | number | How many Telegram Stars were the prize. |
| `is_unclaimed`? | true or false | The winner has not taken it. |
{: .fields }

**Part of** [ChatBoost](#chatboost), [ChatBoostRemoved](updates.md#chatboostremoved)

## BoostSlot

One of the boosts this account can give.

| Field | Type | Meaning |
|---|---|---|
| `slot` | number | Its number, for `boostChat`. |
| `chat`? | [Chat](chats.md#chat) | Where it is used. |
| `add_date` | number | Since when. |
| `expiration_date` | number | Until when. |
| `cooldown_until_date`? | number | Before this date it cannot be moved. |
{: .fields }

**Answer of** [`boostChat`](../user-methods.md#manage-a-chat) (a list), [`getMyBoosts`](../user-methods.md#manage-a-chat) (a list)

```json
{
  "slot": 1,
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "add_date": 1798416000,
  "expiration_date": 1801008000
}
```

## ChatBoostStatus

How far a chat has come with its boosts.

| Field | Type | Meaning |
|---|---|---|
| `level` | number | Its level. |
| `boost_count` | number | How many boosts it has. |
| `current_level_boost_count` | number | How many this level needs. |
| `next_level_boost_count`? | number | How many the next level needs. |
| `gift_code_boost_count`? | number | How many come from gifts. |
| `premium_member_count`? | decimal number | How many members have Telegram Premium. |
| `member_count`? | decimal number | How many members it has, for the same calculation. |
| `boost_url` | text | The link to boost it. |
| `is_boosted_by_me` | true or false | This account has boosted it. |
| `my_boost_slots`? | list of numbers | With these slots. |
{: .fields }

**Answer of** [`getChatBoostStatus`](../user-methods.md#manage-a-chat)

```json
{
  "level": 4,
  "boost_count": 57,
  "current_level_boost_count": 40,
  "next_level_boost_count": 60,
  "boost_url": "https://t.me/boost/team_room",
  "is_boosted_by_me": false
}
```

## StartedVideoChat

A video chat that was started or planned.

| Field | Type | Meaning |
|---|---|---|
| `video_chat_id`? | text | Its number, as in the update [VideoChat](updates.md#videochat) |
{: .fields }

**Answer of** [`startVideoChat`](../user-methods.md#manage-a-chat)

```json
{
  "video_chat_id": "6172839405162738495"
}
```

## VideoChatMembers

A page of everybody in a video chat.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `members` | list of [VideoChatMember](#videochatmember) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getVideoChatMembers`](../user-methods.md#manage-a-chat)

```json
{
  "total_count": 128,
  "members": [
    {"date": 1798416000, "is_muted": false, "can_self_unmute": false, "is_hand_raised": false, "has_video": false, "has_screen": false, "is_left": false, "is_just_joined": false, "is_muted_by_me": false, "is_volume_set_by_admin": false, "is_me": false, "has_joined_video": false}
  ]
}
```

## VideoChatMember

Somebody in a video chat.

| Field | Type | Meaning |
|---|---|---|
| `user`? | [User](chats.md#user) | Who, if it is a person. |
| `sender_chat`? | [Chat](chats.md#chat) | Who, if it is a channel or a group. |
| `date` | number | When they came in. |
| `active_date`? | number | When they have spoken the last time. |
| `volume`? | number | How loud they are, 10000 is normal. |
| `bio`? | text | What they write about themselves. |
| `paid_star_count`? | number | How many Telegram Stars they have given. |
| `is_muted` | true or false | The microphone is off. |
| `can_self_unmute` | true or false | They may switch it on themselves. |
| `is_hand_raised` | true or false | They want to speak. |
| `has_video` | true or false | With a camera. |
| `has_screen` | true or false | They show their screen. |
| `is_left` | true or false | They have gone. |
| `is_just_joined` | true or false | They have just come in. |
| `is_muted_by_me` | true or false | Only you do not hear them. |
| `is_volume_set_by_admin` | true or false | An administrator has chosen how loud they are. |
| `is_me` | true or false | It is this account. |
| `has_joined_video` | true or false | They receive video. |
{: .fields }

**Part of** [VideoChatMembers](#videochatmembers)

