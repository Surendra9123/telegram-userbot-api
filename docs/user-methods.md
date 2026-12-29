---
title: Methods for user accounts
description: Chats, history, search, contacts, stories, folders, privacy, buttons of bots and scheduled messages
parent: Methods
nav_order: 2
---

# Methods for user accounts

The column "Answer" leads to the [type](types.md) that comes back, with all its fields and an example.

## Chats, history and members

| Method | Parameters | Answer |
|---|---|---|
| `getChats` | `limit` (up to 100), `archived`, `offset` | [Chats](types/chats.md#chats): for every chat the last message, what is unread, whether it is pinned or muted |
| `getChatHistory` | `chat_id`, `limit` (up to 100), `offset_id` (older than this message), `offset_date`, `min_id`, `max_id`, `add_offset`, `message_thread_id` | [Messages](types/messages.md#messages), newest first |
| `getMessages` | `chat_id`, `message_ids` (up to 100) or `message_id` | list of [Message](types/messages.md#message), only those that exist |
| `searchMessages` | `query`, `chat_id` (all chats if left out), `filter`, `from_user_id`, `min_date`, `max_date`, `limit`, `offset_id`; for all chats `offset` | [Messages](types/messages.md#messages) |
| `readChatHistory` | `chat_id`, `message_id` (everything if left out), `message_thread_id` | `true` |
| `joinChat` | `chat_id` (`@username`) or `invite_link` | [JoinedChat](types/chats.md#joinedchat): joined, or only asked to join |
| `getInviteLinkInfo` | `invite_link` | [InviteLinkInfo](types/chats.md#invitelinkinfo): what is behind it, without joining |
| `getChatMembers` | `chat_id`, `limit` (up to 200), `offset`, `query`, `filter`: `recent`, `search`, `administrators`, `bots`, `contacts`, `restricted`, `banned` | [ChatMembers](types/members.md#chatmembers) |
| `addChatMembers` | `chat_id`, `user_ids` | [MissingUsers](types/members.md#missingusers): who could not be added because of their privacy settings |
| `getChatInviteLinks` | `chat_id`, `limit`, `user_id` (another administrator), `revoked` | [ChatInviteLinks](types/members.md#chatinvitelinks) |
| `getChatJoinRequests` | `chat_id`, `limit`, `query`, `invite_link` | [JoinRequests](types/members.md#joinrequests) |
| `getForumTopics` | `chat_id`, `limit`, `query` | [ForumTopics](types/members.md#forumtopics) |
| `createGroup` | `title`, `user_ids` | [Chat](types/chats.md#chat), the new one |
| `createSupergroup`, `createChannel` | `title`, `description`, `is_forum` | [Chat](types/chats.md#chat), the new one |
| `getContacts` | | list of [User](types/chats.md#user) |
| `addContact` | `user_id` or `phone_number`, `first_name`, `last_name` | [User](types/chats.md#user) |
| `deleteContacts` | `user_ids` | `true` |
| `blockUser`, `unblockUser` | `user_id` | `true` |
| `getCommonChats` | `user_id`, `limit` | list of [Chat](types/chats.md#chat) |
| `getBlockedUsers` | `limit` (up to 100), `offset` | [BlockedUsers](types/chats.md#blockedusers) |
| `importContacts` | `contacts`: a list of `phone_number`, `first_name`, `last_name` | [ImportedContacts](types/chats.md#importedcontacts): who was found and who was not |
| `searchChats` | `query`, `limit` | [FoundChats](types/chats.md#foundchats): public chats and people |
| `getSimilarChats` | `chat_id` of a channel, or none for suggestions | [SimilarChats](types/chats.md#similarchats) |
| `getTopChats` | `filter`: `users`, `groups`, `channels`, `bots`, `inline_bots`, `web_apps`, `calls`, `forwards`; `limit`, `offset` | list of [Chat](types/chats.md#chat), those you use most |
| `votePoll` | `chat_id`, `message_id`, `option_ids` | [Poll](types/media.md#poll) |
| `setMyUsername` | `username` | `true` |

`filter` of `searchMessages`: `photo`, `video`, `photo_video`, `document`, `url`, `animation`, `voice`, `audio`, `chat_photo`, `voice_or_video_note`, `video_note`, `mention`, `location`, `contact`, `pinned`, `poll`.

## People and messages

| Method | Parameters | Answer |
|---|---|---|
| `resolvePeer` | `chat_id` (number, `@username`, link, `me`) or `phone_number` | [Peer](types/chats.md#peer): the chat, and what the raw methods need. See [Access hashes](access-hashes.md) |
| `getUsers` | `user_ids` (up to 200) or `user_id` | list of [User](types/chats.md#user), those that were found, with status and phone number |
| `getMessageLink` | `chat_id`, `message_id`, `in_thread` | text: the link to a message in a channel or supergroup |
| `getMessageByLink` | `link` (`t.me/name/5`, `t.me/c/123/5`, `tg://…`, also to a comment) | [Message](types/messages.md#message) |
| `getDiscussionMessage` | `chat_id`, `message_id` of a post | [Message](types/messages.md#message), the same post in the discussion group. Its comments: `getChatHistory` with the post as `message_thread_id` |
| `getMessageReactions` | `chat_id`, `message_id`, `limit`, `offset` | [GivenReactions](types/messages.md#givenreactions): who reacted with what |
| `getMessageViewers` | `chat_id`, `message_id` | list of [MessageViewer](types/messages.md#messageviewer): who read an own message in a small group, and when |
| `translateText` | `to_language_code`, and `text` or `chat_id` with `message_id` or `message_ids` | [Translation](types/messages.md#translation), with `message_ids` a list of them |
| `checkUsername` | `username`, `chat_id` for the name of a chat | `true` if it is free, otherwise `false` |
| `getMediaGroup` | `chat_id`, `message_id` of any part | list of [Message](types/messages.md#message), the whole album |
| `copyMediaGroup`, `forwardMediaGroup` | `chat_id`, `from_chat_id`, `message_id` of any part | list of [MessageId](types/messages.md#messageid), one for each part |
| `transcribeAudio` | `chat_id`, `message_id` of a voice or video message | [Transcription](types/messages.md#transcription). Needs Telegram Premium |
| `addChecklistTasks` | `chat_id`, `message_id`, `tasks` | `true` |
| `markChecklistTasks` | `chat_id`, `message_id`, `done_task_ids`, `open_task_ids` | `true` |
| `getAvailableReactions` | | list of [AvailableReaction](types/messages.md#availablereaction), every emoji that works as a reaction |

## Chat list and settings of a chat

| Method | Parameters | Answer |
|---|---|---|
| `archiveChat`, `unarchiveChat`, `pinChat`, `unpinChat` | `chat_id` | `true` |
| `muteChat`, `unmuteChat` | `chat_id`, `duration` in seconds or `until_date`; for good without both | `true` |
| `markChatUnread` | `chat_id`, `unread=false` takes the mark away | `true` |
| `readMentions`, `readReactions` | `chat_id`, `message_thread_id` | `true` |
| `saveDraft` | `chat_id`, `text`, `parse_mode`, `reply_parameters`; without `text` the draft is deleted | `true` |
| `deleteChatHistory` | `chat_id`, `max_id`, `keep_chat`; only for this account, unless `revoke=true` | `true` |
| `deleteChat` | `chat_id` of an own channel or group. **It is gone for all members** | `true` |
| `setSlowMode` | `chat_id`, `slow_mode_delay` | `true` |
| `setChatUsername` | `chat_id`, `username`; empty takes it away | `true` |
| `setChatProtectedContent` | `chat_id`, `has_protected_content` | `true` |
| `setChatMessageAutoDeleteTime` | `chat_id`, `message_auto_delete_time` in seconds, 0: never | `true` |
| `getSendAsChats` | `chat_id` | list of [SendAsChat](types/chats.md#sendaschat): in whose name you can write there |
| `setSendAsChat` | `chat_id`, `sender_chat_id` | `true` |
| `setOnlineStatus` | `online` | `true` |

## Folders of the chat list

| Method | Parameters | Answer |
|---|---|---|
| `getChatFolders` | | list of [ChatFolder](types/chats.md#chatfolder) |
| `createChatFolder` | `name`, `icon_emoji`, `included_chat_ids`, `excluded_chat_ids`, `pinned_chat_ids`, and what else belongs in it: `include_contacts`, `include_non_contacts`, `include_groups`, `include_channels`, `include_bots`, `exclude_muted`, `exclude_read`, `exclude_archived` | [ChatFolder](types/chats.md#chatfolder) |
| `editChatFolder` | `folder_id`, and what changes | [ChatFolder](types/chats.md#chatfolder) |
| `addChatsToFolder`, `removeChatsFromFolder` | `folder_id`, `chat_ids` | [ChatFolder](types/chats.md#chatfolder) |
| `deleteChatFolder` | `folder_id` | `true` |
| `setChatFolderOrder` | `folder_ids` | `true` |

## Manage a chat

| Method | Parameters | Answer |
|---|---|---|
| `setChatOptions` | `chat_id`, and any of `is_forum` (with `has_topic_tabs`), `show_signatures`, `show_profiles`, `join_by_request`, `join_to_send_messages`, `has_visible_history`, `has_hidden_members`, `has_aggressive_anti_spam_enabled` | `true` |
| `setChatAvailableReactions` | `chat_id`, `available_reactions`: a list of emoji, `[]` for none, `"all"` for all; `allow_custom_emoji`, `max_reaction_count` | `true` |
| `setChatDiscussionGroup` | `chat_id` of a channel, `linked_chat_id`; without it the link is removed | `true` |
| `getChatEventLog` | `chat_id`, `event_types`, `user_ids`, `query`, `limit`, `offset` | [ChatEvents](types/members.md#chatevents): what administrators and members did |
| `getChatOnlineCount` | `chat_id` | a number |
| `deleteUserHistory` | `chat_id`, `user_id`: deletes everything this person wrote there | `true` |
| `getChatInviteLinkMembers` | `chat_id`, `invite_link`, `query`, `limit` | [InviteLinkMembers](types/members.md#invitelinkmembers): who joined with it |
| `deleteChatInviteLink` | `chat_id`, `invite_link`, which was revoked before | `true` |
| `approveAllChatJoinRequests`, `declineAllChatJoinRequests` | `chat_id`, `invite_link` | `true` |
| `startVideoChat` | `chat_id`, `title`, `schedule_date` | [StartedVideoChat](types/members.md#startedvideochat) |
| `setVideoChatTitle`, `inviteToVideoChat`, `endVideoChat` | `chat_id`; `title`; `user_ids` | `true` |

`event_types`: `join`, `leave`, `invite`, `ban`, `unban`, `restrict`, `unrestrict`, `promote`, `demote`, `info`, `settings`, `pin`, `edit`, `delete`, `video_chat`, `invite_link`, `send`, `topic`, `subscription`, `tag`.

## Stories

Without `chat_id` they are about your own stories, with it about those of a channel you manage or of somebody else.

| Method | Parameters | Answer |
|---|---|---|
| `sendStory` | `photo` or `video`, `caption`, `active_period` in seconds (a day), `privacy`, `allowed_chat_ids`, `forbidden_chat_ids`, `post_to_chat_page`, `protect_content`, `chat_id` | [Story](types/stories.md#story) |
| `editStory` | `story_id`, and what changes | [Story](types/stories.md#story) |
| `deleteStories`, `pinStories`, `unpinStories` | `story_ids`, `chat_id` | `true` |
| `getChatStories` | `chat_id`, `filter`: `active`, `pinned`, `archived`; `limit`, `offset_id` | [ChatStories](types/stories.md#chatstories) |
| `getStories` | `chat_id`, `story_ids` | list of [Story](types/stories.md#story) |
| `getActiveStories` | `archived`, `offset` | [ActiveStories](types/stories.md#activestories): those of everybody you follow |
| `readStories` | `chat_id`, `story_id` (all if left out) | `true` |
| `setStoryReaction` | `chat_id`, `story_id`, `reaction` | `true` |
| `getStoryViewers` | `story_id`, `query`, `limit`, `offset` | [StoryViewers](types/stories.md#storyviewers) |

## Your account

| Method | Parameters | Answer |
|---|---|---|
| `getMySessions` | | list of [Session](types/account.md#session): every device and program that is logged in |
| `terminateSession`, `confirmSession` | `session_id` | `true` |
| `terminateOtherSessions` | logs out everything except this program | `true` |
| `getPrivacy` | `setting` | [Privacy](types/account.md#privacy): who may see or do it |
| `setPrivacy` | `setting`, `privacy`: `everybody`, `contacts`, `close_friends`, `nobody`; exceptions: `allowed_chat_ids`, `forbidden_chat_ids`, `allow_premium_users`, `allow_bots` | [Privacy](types/account.md#privacy), as it is now |
| `setMyBirthday` | `day`, `month`, `year`; nothing removes it | `true` |
| `setMyPersonalChannel` | `chat_id`; nothing removes it | `true` |
| `setMyEmojiStatus` | `emoji_status_custom_emoji_id`, `emoji_status_expiration_date`; nothing removes it. Needs Telegram Premium | `true` |
| `getMyStickerSets` | | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| `addStickerSet`, `removeStickerSet` | `name` or link | `true` |
| `getMyStarBalance` | | [StarAmount](types/account.md#staramount) |
| `declineCall` | `call_id` from the update `call` | `true` |

`setting`: `last_seen`, `profile_photo`, `bio`, `birthday`, `phone_number`, `find_by_phone_number`, `forwards`, `invites`, `calls`, `peer_to_peer_calls`, `voice_messages`, `messages`, `gifts`, `music`.

## Using bots

| Method | Parameters | Answer |
|---|---|---|
| `startBot` | `chat_id` of the bot, `start_parameter` | [Message](types/messages.md#message), the one that was sent |
| `clickButton` | `chat_id`, `message_id`, and the button: `text`, or `row` and `column` from 0, or `callback_data`. A button of a reply keyboard sends its text | [Clicked](types/buttons.md#clicked): the button and what the bot answers |
| `getInlineBotResults` | `bot`, `query`, `offset`, `chat_id` | [InlineResults](types/buttons.md#inlineresults) |
| `sendInlineBotResult` | `chat_id`, `query_id`, `result_id`, `hide_via_bot`, `reply_parameters`, `schedule_date` | [Message](types/messages.md#message), the one that was sent |
| `getWebAppUrl` | `bot`, and `name` of the app or `url` of a button; `start_parameter`, `chat_id`, `platform` | [WebAppUrl](types/buttons.md#webappurl): the address with your login for this app. Keep it to yourself |

The buttons under a message are in `reply_markup.inline_keyboard`, as in the Bot API, and the keyboard of a bot is in `reply_keyboard`. What a button can do: [Button](types/buttons.md#button)

## Later

With `schedule_date`, Telegram keeps the message and sends it at that time, even if this server is off. In Saved Messages it is a reminder. The answer has `is_scheduled: true`, and the `message_id` only counts among the scheduled messages of the chat. A time less than 10 seconds ahead sends at once.

| Method | Parameters | Answer |
|---|---|---|
| `getScheduledMessages` | `chat_id`, `message_ids` (all if left out) | list of [Message](types/messages.md#message) |
| `sendScheduledMessages` | `chat_id`, `message_ids`: sends them now | list of [Message](types/messages.md#message), with their new numbers |
| `deleteScheduledMessages` | `chat_id`, `message_ids` | `true` |
