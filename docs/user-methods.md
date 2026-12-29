---
title: Methods for user accounts
description: Chats, history, search, contacts, stories, folders, privacy, buttons of bots and scheduled messages
parent: Methods
nav_order: 2
---

# Methods for user accounts

## Chats, history and members

| Method | Parameters | Answer |
|---|---|---|
| `getChats` | `limit` (up to 100), `archived`, `offset` | `chats` with `chat`, `last_message`, `unread_count`, `is_pinned`, `is_muted`, …, and `next_offset` for the next page |
| `getChatHistory` | `chat_id`, `limit` (up to 100), `offset_id` (older than this message), `offset_date`, `min_id`, `max_id`, `add_offset`, `message_thread_id` | `total_count`, `messages`, newest first |
| `getMessages` | `chat_id`, `message_ids` (up to 100) or `message_id` | the messages that exist |
| `searchMessages` | `query`, `chat_id` (all chats if left out), `filter`, `from_user_id`, `min_date`, `max_date`, `limit`, `offset_id`; for all chats `offset` | `total_count`, `messages`, `next_offset` |
| `readChatHistory` | `chat_id`, `message_id` (everything if left out), `message_thread_id` | |
| `joinChat` | `chat_id` (`@username`) or `invite_link` | `status`: `joined` or `requested`, `chat` |
| `getInviteLinkInfo` | `invite_link` | what is behind it, without joining |
| `getChatMembers` | `chat_id`, `limit` (up to 200), `offset`, `query`, `filter`: `recent`, `search`, `administrators`, `bots`, `contacts`, `restricted`, `banned` | `total_count`, `members` |
| `addChatMembers` | `chat_id`, `user_ids` | `missing_user_ids`: who could not be added because of their privacy settings |
| `getChatInviteLinks`, `getChatJoinRequests`, `getForumTopics` | `chat_id`, `limit` | |
| `createGroup` | `title`, `user_ids` | the new chat |
| `createSupergroup`, `createChannel` | `title`, `description`, `is_forum` | the new chat |
| `getContacts`, `addContact`, `deleteContacts` | `user_id` or `phone_number`, `first_name`, `last_name`; `user_ids` | |
| `blockUser`, `unblockUser`, `getCommonChats` | `user_id` | |
| `getBlockedUsers` | `limit` (up to 100), `offset` | `total_count`, `blocked` with `user` or `chat`, and `date` |
| `importContacts` | `contacts`: a list of `phone_number`, `first_name`, `last_name` | `users`, `not_found`, `try_later` |
| `searchChats` | `query`, `limit` | public chats and people: `my_chats` that you know, `chats` for all others |
| `getSimilarChats` | `chat_id` of a channel, or none for suggestions | `total_count`, `chats` |
| `getTopChats` | `filter`: `users`, `groups`, `channels`, `bots`, `inline_bots`, `web_apps`, `calls`, `forwards`; `limit`, `offset` | the chats you use most |
| `votePoll` | `chat_id`, `message_id`, `option_ids` | the poll |
| `setMyUsername` | `username` | |

`filter` of `searchMessages`: `photo`, `video`, `photo_video`, `document`, `url`, `animation`, `voice`, `audio`, `chat_photo`, `voice_or_video_note`, `video_note`, `mention`, `location`, `contact`, `pinned`, `poll`.

## People and messages

| Method | Parameters | Answer |
|---|---|---|
| `resolvePeer` | `chat_id` (number, `@username`, link, `me`) or `phone_number` | `chat`, `access_hash` as text, and `input_peer` for the raw methods. See [Access hashes](access-hashes.md) |
| `getUsers` | `user_ids` (up to 200) or `user_id` | the users that were found, with `status` (`online`, `offline`, `recently`, `last_week`, `last_month`, `long_ago`), `last_online_date`, `phone_number`, `is_contact`, `is_verified`, `is_deleted`, … |
| `getMessageLink` | `chat_id`, `message_id`, `in_thread` | the link to a message in a channel or supergroup |
| `getMessageByLink` | `link` (`t.me/name/5`, `t.me/c/123/5`, `tg://…`, also to a comment) | the message |
| `getDiscussionMessage` | `chat_id`, `message_id` of a post | the same post in the discussion group. Its comments: `getChatHistory` with the post as `message_thread_id` |
| `getMessageReactions` | `chat_id`, `message_id`, `limit`, `offset` | who reacted with what, `next_offset` |
| `getMessageViewers` | `chat_id`, `message_id` | who read an own message in a small group, and when |
| `translateText` | `to_language_code`, and `text` or `chat_id` with `message_id` or `message_ids` | `text`, `entities` |
| `checkUsername` | `username`, `chat_id` for the name of a chat | whether it is free |
| `getMediaGroup` | `chat_id`, `message_id` of any part | all messages of an album |
| `copyMediaGroup`, `forwardMediaGroup` | `chat_id`, `from_chat_id`, `message_id` of any part | the new `message_id` of each part |
| `transcribeAudio` | `chat_id`, `message_id` of a voice or video message | `text`, `is_final`. Needs Telegram Premium |
| `addChecklistTasks` | `chat_id`, `message_id`, `tasks` | |
| `markChecklistTasks` | `chat_id`, `message_id`, `done_task_ids`, `open_task_ids` | |
| `getAvailableReactions` | | every emoji that works as a reaction |

## Chat list and settings of a chat

| Method | Parameters |
|---|---|
| `archiveChat`, `unarchiveChat`, `pinChat`, `unpinChat` | `chat_id` |
| `muteChat`, `unmuteChat` | `chat_id`, `duration` in seconds or `until_date`; for good without both |
| `markChatUnread` | `chat_id`, `unread=false` takes the mark away |
| `readMentions`, `readReactions` | `chat_id`, `message_thread_id` |
| `saveDraft` | `chat_id`, `text`, `parse_mode`, `reply_parameters`; without `text` the draft is deleted |
| `deleteChatHistory` | `chat_id`, `max_id`, `keep_chat`; only for this account, unless `revoke=true` |
| `deleteChat` | `chat_id` of an own channel or group. **It is gone for all members** |
| `setSlowMode` | `chat_id`, `slow_mode_delay` |
| `setChatUsername` | `chat_id`, `username`; empty takes it away |
| `setChatProtectedContent` | `chat_id`, `has_protected_content` |
| `setChatMessageAutoDeleteTime` | `chat_id`, `message_auto_delete_time` in seconds, 0: never |
| `getSendAsChats`, `setSendAsChat` | `chat_id`, `sender_chat_id` |
| `setOnlineStatus` | `online` |

## Folders of the chat list

| Method | Parameters |
|---|---|
| `getChatFolders` | |
| `createChatFolder` | `name`, `icon_emoji`, `included_chat_ids`, `excluded_chat_ids`, `pinned_chat_ids`, and what else belongs in it: `include_contacts`, `include_non_contacts`, `include_groups`, `include_channels`, `include_bots`, `exclude_muted`, `exclude_read`, `exclude_archived` |
| `editChatFolder` | `folder_id`, and what changes |
| `addChatsToFolder`, `removeChatsFromFolder` | `folder_id`, `chat_ids` |
| `deleteChatFolder` | `folder_id` |
| `setChatFolderOrder` | `folder_ids` |

## Manage a chat

| Method | Parameters | |
|---|---|---|
| `setChatOptions` | `chat_id`, and any of `is_forum` (with `has_topic_tabs`), `show_signatures`, `show_profiles`, `join_by_request`, `join_to_send_messages`, `has_visible_history`, `has_hidden_members`, `has_aggressive_anti_spam_enabled` | |
| `setChatAvailableReactions` | `chat_id`, `available_reactions`: a list of emoji, `[]` for none, `"all"` for all; `allow_custom_emoji`, `max_reaction_count` | |
| `setChatDiscussionGroup` | `chat_id` of a channel, `linked_chat_id`; without it the link is removed | |
| `getChatEventLog` | `chat_id`, `event_types`, `user_ids`, `query`, `limit`, `offset` | what administrators and members did: `events`, `next_offset` |
| `getChatOnlineCount` | `chat_id` | a number |
| `deleteUserHistory` | `chat_id`, `user_id` | deletes everything this person wrote there |
| `getChatInviteLinkMembers` | `chat_id`, `invite_link`, `query`, `limit` | who joined with it |
| `deleteChatInviteLink` | `chat_id`, `invite_link`, which was revoked before | |
| `approveAllChatJoinRequests`, `declineAllChatJoinRequests` | `chat_id`, `invite_link` | |
| `startVideoChat` | `chat_id`, `title`, `schedule_date` | |
| `setVideoChatTitle`, `inviteToVideoChat`, `endVideoChat` | `chat_id`; `title`; `user_ids` | |

`event_types`: `join`, `leave`, `invite`, `ban`, `unban`, `restrict`, `unrestrict`, `promote`, `demote`, `info`, `settings`, `pin`, `edit`, `delete`, `video_chat`, `invite_link`, `send`, `topic`, `subscription`, `tag`.

## Stories

Without `chat_id` they are about your own stories, with it about those of a channel you manage or of somebody else.

| Method | Parameters | Answer |
|---|---|---|
| `sendStory` | `photo` or `video`, `caption`, `active_period` in seconds (a day), `privacy`, `allowed_chat_ids`, `forbidden_chat_ids`, `post_to_chat_page`, `protect_content`, `chat_id` | the story |
| `editStory` | `story_id`, and what changes | the story |
| `deleteStories`, `pinStories`, `unpinStories` | `story_ids`, `chat_id` | |
| `getChatStories` | `chat_id`, `filter`: `active`, `pinned`, `archived`; `limit`, `offset_id` | `stories` |
| `getStories` | `chat_id`, `story_ids` | the stories |
| `getActiveStories` | `archived`, `offset` | the stories of everybody you follow, `next_offset` |
| `readStories` | `chat_id`, `story_id` (all if left out) | |
| `setStoryReaction` | `chat_id`, `story_id`, `reaction` | |
| `getStoryViewers` | `story_id`, `query`, `limit`, `offset` | `views`, `viewers`, `next_offset` |

## Your account

| Method | Parameters | |
|---|---|---|
| `getMySessions` | | every device and program that is logged in |
| `terminateSession`, `confirmSession` | `session_id` | |
| `terminateOtherSessions` | | logs out everything except this program |
| `getPrivacy` | `setting` | who may see or do it |
| `setPrivacy` | `setting`, `privacy`: `everybody`, `contacts`, `close_friends`, `nobody`; exceptions: `allowed_chat_ids`, `forbidden_chat_ids`, `allow_premium_users`, `allow_bots` | |
| `setMyBirthday` | `day`, `month`, `year`; nothing removes it | |
| `setMyPersonalChannel` | `chat_id`; nothing removes it | |
| `setMyEmojiStatus` | `emoji_status_custom_emoji_id`, `emoji_status_expiration_date`; nothing removes it | needs Telegram Premium |
| `getMyStickerSets`, `addStickerSet`, `removeStickerSet` | `name` or link | |
| `getMyStarBalance` | | `amount` |
| `declineCall` | `call_id` from the update `call` | |

`setting`: `last_seen`, `profile_photo`, `bio`, `birthday`, `phone_number`, `find_by_phone_number`, `forwards`, `invites`, `calls`, `peer_to_peer_calls`, `voice_messages`, `messages`, `gifts`, `music`.

## Using bots

| Method | Parameters | Answer |
|---|---|---|
| `startBot` | `chat_id` of the bot, `start_parameter` | the sent message |
| `clickButton` | `chat_id`, `message_id`, and the button: `text`, or `row` and `column` from 0, or `callback_data` | `type`, `button`, and for `callback` the bot's answer: `text`, `show_alert`, `url`. A button of a reply keyboard sends its text |
| `getInlineBotResults` | `bot`, `query`, `offset`, `chat_id` | `query_id`, `results`, `next_offset` |
| `sendInlineBotResult` | `chat_id`, `query_id`, `result_id`, `hide_via_bot`, `reply_parameters`, `schedule_date` | the sent message |
| `getWebAppUrl` | `bot`, and `name` of the app or `url` of a button; `start_parameter`, `chat_id`, `platform` | `url` with your login for this app. Keep it to yourself |

Buttons under a message are in `reply_markup.inline_keyboard`, as in the Bot API. Data that is not text is in `callback_data_base64`. The keyboard of a bot is in `reply_keyboard`.

## Later

With `schedule_date`, Telegram keeps the message and sends it at that time, even if this server is off. In Saved Messages it is a reminder. The answer has `is_scheduled: true`, and the `message_id` only counts among the scheduled messages of the chat. A time less than 10 seconds ahead sends at once.

`getScheduledMessages` (`chat_id`, `message_ids` or all), `sendScheduledMessages` (now) and `deleteScheduledMessages` work with them.
