// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

const has = (...names) => (message) => names.some((name) => message[name] !== undefined);
const kind = (...types) => (message) => types.includes(message.chat.type);
const list = (given) => (Array.isArray(given) ? given : [given]);
const words = (message) => message.text ?? message.caption ?? "";

export const command = (commands, prefixes = "./") => {
  const names = list(commands).map((name) => name.toLowerCase());
  return (message) => {
    const text = words(message);
    const start = [...prefixes].find((one) => text.startsWith(one));
    const parts = start === undefined ? [] : text.slice(start.length).split(/\s+/);
    if (!parts[0] || !names.includes(parts[0].split("@")[0].toLowerCase())) return false;
    Object.defineProperty(message, "command", { value: parts.filter(Boolean), configurable: true });
    return true;
  };
};

export const regex = (pattern) => (message) => {
  const found = words(message).match(pattern);
  Object.defineProperty(message, "matches", { value: found, configurable: true });
  return found !== null;
};

const oneOf = (who, wanted, client) => {
  if (!who) return false;
  const names = wanted.filter((one) => typeof one === "string").map((one) => one.toLowerCase().replace(/^@/, ""));
  return wanted.includes(who.id) || names.includes(who.username?.toLowerCase()) || (names.includes("me") && who.id === client.me?.id);
};

export const user = (users) => (message) => oneOf(message.from, list(users), message.client);
export const chat = (chats) => (message) => oneOf(message.chat, list(chats), message.client);

export const every = (...tests) => (message) => tests.every((test) => test(message));
export const any = (...tests) => (message) => tests.some((test) => test(message));
export const not = (test) => (message) => !test(message);

export const all = () => true;
export const me = (message) => message.isMine;
export const incoming = not(me);
export const text = has("text");
export const caption = has("caption");
export const photo = has("photo");
export const video = has("video");
export const audio = has("audio");
export const voice = has("voice");
export const document = has("document");
export const animation = has("animation");
export const sticker = has("sticker");
export const videoNote = has("video_note");
export const location = has("location");
export const contact = has("contact");
export const poll = has("poll");
export const media = has("media_type");
export const reply = has("reply_to_message");
export const forwarded = has("forward_origin");
export const service = has("service_type");
export const edited = has("edit_date");
export const privateChat = kind("private");
export const group = kind("group", "supergroup");
export const channel = kind("channel");
export const bot = (message) => Boolean(message.from?.is_bot);
export const newChatMembers = has("new_chat_members");
export const leftChatMember = has("left_chat_member");
