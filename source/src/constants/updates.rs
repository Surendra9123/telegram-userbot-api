// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use std::time::Duration;

pub const COMMON: i64 = 0;
pub const BOT: i64 = -1;
pub const QUERY: i64 = -2;
pub const GAP_WAIT: f64 = 0.3;
pub const COUNT_REST: f64 = 5.0;
pub const SILENCE: f64 = 900.0;
pub const CHANNELS_AT_ONCE: usize = 10;
pub const PATIENCE: f64 = 3.0;
pub const CATCH_UP_TRIES: u32 = 4;
pub const TEXTS_IN_MEMORY: usize = if cfg!(feature = "fake") { 16 << 10 } else { 64 << 10 };
pub const USUAL_LENGTH: usize = 1024;
pub const COMPLAIN_EVERY: f64 = 3600.0;
pub const MARKS_KEPT: usize = 5000;
pub const USUAL_UPDATES: [&str; 4] = ["message", "edited_message", "channel_post", "edited_channel_post"];
pub const USUAL_FOR_BOTS: [&str; 22] = [
    "callback_query",
    "inline_query",
    "chosen_inline_result",
    "pre_checkout_query",
    "shipping_query",
    "purchased_paid_media",
    "my_chat_member",
    "chat_join_request",
    "poll",
    "poll_answer",
    "business_connection",
    "business_message",
    "edited_business_message",
    "deleted_business_messages",
    "guest_message",
    "widget_query",
    "shared_widget_query",
    "stopped_message_generation",
    "managed_bot",
    "subscription",
    "chat_boost",
    "removed_chat_boost",
];

pub const LONGEST_READER_REST: f64 = 1.0;
pub const PLACE_LIMIT: f64 = 15.0;
pub const CHANNEL_LIMIT: i32 = 100;
pub const BOT_CHANNEL_LIMIT: i32 = 100_000;
pub const POSITION_LOST: [&str; 3] = ["PERSISTENT_TIMESTAMP_INVALID", "PERSISTENT_TIMESTAMP_EMPTY", "DATE_EMPTY"];
pub const RETRY_MAX: f64 = 5.0;
pub const SHOW_REFUSED_AFTER: f64 = 5.0;
pub const STATE_MARK: &str = " state";
pub const AROUND_MARK: &str = " around";
pub const AGAIN_MARK: &str = " again";
pub const MISSED: &str = "updates_missed";
pub const WATCHED_CHATS: usize = 10;
pub const WATCH_EVERY: f64 = if cfg!(feature = "fake") { 1.0 } else { 15.0 };
pub const USUAL_WATCH: i64 = 600;
pub const LONGEST_WATCH: i64 = 86_400;
pub const COMPLETED_WITHIN: f64 = 5.0;
pub const COMPLETED_AT_ONCE: usize = 100;

pub const CONNECTION: &str = "connection";
pub const FRESH: i64 = 60;
pub const REACTIONS_KEPT: (usize, f64) = (5000, 86_400.0);
pub const REQUESTERS_KEPT: (usize, f64) = (5000, 7.0 * 86_400.0);
pub const QUERIES_KEPT: (usize, f64) = (5000, 3600.0);
pub const PHONES_KEPT: (usize, f64) = (1000, 86_400.0);
pub const GONE_KEPT: (usize, f64) = (5000, 3600.0);
pub const ROOMS_KEPT: usize = 1000;
pub const ROOM_KEPT_FOR: i64 = 7 * 86_400;
pub const ROOM_NOTED_EVERY: i64 = 86_400;
pub const TIDY_EVERY: f64 = if cfg!(feature = "fake") { 1.0 } else { 60.0 };
pub const TELL_OF_CHANGES: [&str; 21] = [
    "updateChannel",
    "updateChat",
    "updateChannelParticipant",
    "updateChatParticipant",
    "updateChatParticipants",
    "updateChatParticipantAdd",
    "updateChatParticipantDelete",
    "updateChatParticipantAdmin",
    "updateChatParticipantRank",
    "updateChatDefaultBannedRights",
    "updatePinnedMessages",
    "updatePinnedChannelMessages",
    "updatePinnedForumTopic",
    "updatePinnedForumTopics",
    "updateUser",
    "updateUserName",
    "updateUserPhone",
    "updateUserEmojiStatus",
    "updatePeerBlocked",
    "updatePeerSettings",
    "updateGroupCall",
];
pub const ROOM_SOUGHT_WITHIN: f64 = if cfg!(feature = "fake") { 2.0 } else { 10.0 };
pub const ROOMS_ASKED_AT_ONCE: usize = 20;
pub const ROOM_WALK_LASTS: f64 = if cfg!(feature = "fake") { 2.0 } else { 600.0 };
pub const ROOM_PAUSE_FOUND: f64 = if cfg!(feature = "fake") { 0.5 } else { 60.0 };
pub const ROOM_PAUSE_FAILED: f64 = if cfg!(feature = "fake") { 1.0 } else { 60.0 };
pub const ROOM_PAUSE: f64 = if cfg!(feature = "fake") { 3.0 } else { 600.0 };
pub const ROOM_PAUSE_MAX: f64 = if cfg!(feature = "fake") { 12.0 } else { 21_600.0 };
pub const PARTS_IN_ALBUM: usize = 10;
pub const ALBUM_WAIT: f64 = 0.25;
pub const AWAY_TOLD_AFTER: f64 = if cfg!(feature = "fake") { 2.0 } else { 10.0 };

pub const MOST_HOOK_CONNECTIONS: i64 = 1000;
pub const USUAL_HOOK_CONNECTIONS: i64 = 40;
pub const HOOK_ANSWER_LIMIT: Duration = Duration::from_secs(60);
pub const HOOK_AWAY_MAX: f64 = 5.0;
pub const HOOK_WARN_EVERY: f64 = 60.0;
pub const HOOK_REFUSED_MAX: f64 = 60.0;
pub const HOOK_LONGEST_PAUSE: f64 = 3600.0;
pub const BIGGEST_PEM: usize = 1 << 20;
pub const BIGGEST_HOOK_ANSWER: usize = 1 << 20;
pub const NOT_IN_ANSWERS: [&str; 5] = ["setwebhook", "deletewebhook", "close", "logout", "exportsessionstring"];

pub const DEEPEST_RULE: usize = 50;
pub const TEXT_FIELDS: [&str; 5] = ["text", "caption", "data", "query", "invoice_payload"];

pub const MESSAGES_KEPT: usize = 5000;
pub const MESSAGE_BYTES_KEPT: usize = 256 << 10;
pub const REFERENCES_KEPT: usize = 5000;
pub const POLLS_KEPT: (usize, f64) = (500, 7.0 * 86_400.0);
pub const CONTENTS_KEPT: usize = 10_000;
pub const REPLIED_MARK: &str = "replied";
