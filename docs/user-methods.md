---
title: Methods for user accounts
description: Chats, history, search, contacts, buttons of bots and scheduled messages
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

## Using bots

| Method | Parameters | Answer |
|---|---|---|
| `startBot` | `chat_id` of the bot, `start_parameter` | the sent message |
| `clickButton` | `chat_id`, `message_id`, and the button: `text`, or `row` and `column` from 0, or `callback_data` | `type`, `button`, and for `callback` the bot's answer: `text`, `show_alert`, `url`. A button of a reply keyboard sends its text |
| `getInlineBotResults` | `bot`, `query`, `offset`, `chat_id` | `query_id`, `results`, `next_offset` |
| `sendInlineBotResult` | `chat_id`, `query_id`, `result_id`, `hide_via_bot`, `reply_parameters`, `schedule_date` | the sent message |

Buttons under a message are in `reply_markup.inline_keyboard`, as in the Bot API. Data that is not text is in `callback_data_base64`. The keyboard of a bot is in `reply_keyboard`.

## Later

With `schedule_date`, Telegram keeps the message and sends it at that time, even if this server is off. In Saved Messages it is a reminder. The answer has `is_scheduled: true`, and the `message_id` only counts among the scheduled messages of the chat. A time less than 10 seconds ahead sends at once.

`getScheduledMessages` (`chat_id`, `message_ids` or all), `sendScheduledMessages` (now) and `deleteScheduledMessages` work with them.
