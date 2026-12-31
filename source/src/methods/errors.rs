// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::ApiError;
use crate::constants::texts::NO_SUCH_REPLY;
use serde_json::Value;

pub fn unknown_number() -> ApiError {
    ApiError::new(500, "Internal Server Error: the message was sent, but Telegram did not describe it.")
}

pub fn name_in(e: &ApiError) -> &str {
    e.raw.split_once(' ').map_or_else(|| e.text.rsplit(": ").next().unwrap_or(""), |(_, name)| name)
}

pub fn plainly(e: ApiError, what: &str) -> ApiError {
    let name = name_in(&e);
    let text = match name {
        "MESSAGE_ID_INVALID" | "MSG_ID_INVALID" | "MESSAGE_IDS_EMPTY" | "MESSAGE_NOT_FOUND" if what.is_empty() => "message not found".to_string(),
        "MESSAGE_ID_INVALID" | "MSG_ID_INVALID" | "MESSAGE_IDS_EMPTY" | "MESSAGE_NOT_FOUND" => format!("message to {what} not found"),
        "MESSAGE_NOT_MODIFIED" => "message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message".into(),
        "MESSAGE_AUTHOR_REQUIRED" | "MESSAGE_EDIT_TIME_EXPIRED" => "message can't be edited".into(),
        "MESSAGE_DELETE_FORBIDDEN" => "message can't be deleted".into(),
        "CHAT_FORWARDS_RESTRICTED" => format!("message can't be {}", if what == "copy" { "copied" } else { "forwarded" }),
        "CHAT_ADMIN_REQUIRED" | "RIGHT_FORBIDDEN" | "CHAT_WRITE_FORBIDDEN" => "not enough rights".into(),
        "USER_ADMIN_INVALID" => "user is an administrator of the chat".into(),
        "USER_NOT_PARTICIPANT" => "user is not a member of the chat".into(),
        "USER_ID_INVALID" | "PARTICIPANT_ID_INVALID" | "USER_INVALID" => "user not found".into(),
        "CHAT_ABOUT_NOT_MODIFIED" => "chat description is not modified".into(),
        "GROUPCALL_JOIN_MISSING" => "this account has to be in the video chat to do that.".into(),
        "INVITE_HASH_EMPTY" | "INVITE_HASH_INVALID" | "INVITE_HASH_EXPIRED" => "the invite link is wrong or has expired.".into(),
        _ => return friendly(e, "text"),
    };
    ApiError::bad(text).like(&e)
}

pub fn of_username(e: ApiError) -> ApiError {
    let text = match name_in(&e) {
        "USERNAME_INVALID" => "this username cannot be used.",
        "USERNAME_OCCUPIED" => "this username is taken.",
        "USERNAME_PURCHASE_AVAILABLE" => "this username is for sale on fragment.com.",
        "USERNAMES_ACTIVE_TOO_MUCH" => "too many usernames are active.",
        "CHANNELS_ADMIN_PUBLIC_TOO_MUCH" => "this account has too many public chats; make one of them private first.",
        _ => return plainly(e, ""),
    };
    ApiError::bad(text).like(&e)
}

pub fn unchanged(result: Result<Value, ApiError>) -> Result<Value, ApiError> {
    match result {
        Err(e) if name_in(&e).ends_with("_NOT_MODIFIED") => Ok(true.into()),
        other => other,
    }
}

pub fn friendly(e: ApiError, what: &str) -> ApiError {
    let name = name_in(&e);
    let rights = |what: &str| format!("not enough rights to send {} to the chat", if what == "text" { "text messages".to_string() } else { format!("{}s", what.replace('_', " ")) });
    let (code, text) = match name {
        "PEER_ID_INVALID" | "CHAT_ID_INVALID" | "CHANNEL_INVALID" | "USERNAME_INVALID" | "USERNAME_NOT_OCCUPIED" => (400, "chat not found".to_string()),
        "MESSAGE_EMPTY" => (400, "message text is empty".into()),
        "MESSAGE_TOO_LONG" => (400, "message is too long".into()),
        "MEDIA_CAPTION_TOO_LONG" => (400, "message caption is too long".into()),
        "MEDIA_GROUPED_INVALID" => (400, "can't use the media of the specified type in the album".into()),
        "CHAT_WRITE_FORBIDDEN" | "CHAT_SEND_PLAIN_FORBIDDEN" | "CHAT_ADMIN_REQUIRED" => (400, rights(what)),
        name if name.starts_with("CHAT_SEND_") && name.ends_with("_FORBIDDEN") => (400, rights(what)),
        "USER_IS_BLOCKED" | "YOU_BLOCKED_USER" => (403, "the user is blocked or has blocked this account.".into()),
        "INPUT_USER_DEACTIVATED" => (403, "user is deactivated".into()),
        "CHANNEL_PRIVATE" => (403, "this account is not a member of the chat.".into()),
        "RANDOM_ID_DUPLICATE" => return ApiError::new(500, "Internal Server Error: the message was sent, but its number is unknown because the connection was lost."),
        name if NO_SUCH_REPLY.contains(&name) => (400, "message to be replied not found".into()),
        _ => return e,
    };
    if code == 403 { ApiError::new(403, format!("Forbidden: {text}")) } else { ApiError::bad(text) }.like(&e)
}
