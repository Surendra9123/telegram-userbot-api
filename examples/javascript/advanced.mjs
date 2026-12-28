// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { userbot } from "./userbot.mjs";

const app = userbot();
const me = await app.getMe();
const units = { s: 1, m: 60, h: 3600, d: 86400 };

const answer = (message, text) => app.editMessageText({ chat_id: message.chat.id, message_id: message.message_id, text });

function replied(message) {
  if (!message.reply_to_message) throw new Error("reply to a message with this command");
  return message.reply_to_message.message_id;
}

const commands = {
  async ".ping"(message) {
    const began = Date.now();
    await app.invoke("help.getNearestDc");
    await answer(message, `pong, ${Date.now() - began} ms to Telegram and back`);
  },
  async ".id"(message, [name = message.chat.id]) {
    const peer = await app.resolvePeer({ chat_id: name });
    await answer(message, `id: ${peer.chat.id}\naccess hash: ${peer.access_hash ?? "none"}`);
  },
  async ".who"(message, [name]) {
    const [user] = await app.getUsers({ user_id: name ?? message.chat.id });
    await answer(message, `${user.first_name} (${user.id})\n${user.status ?? "bot"}`);
  },
  async ".translate"(message, [language = "en"]) {
    const { text } = await app.translateText({ chat_id: message.chat.id, message_id: replied(message), to_language_code: language });
    await answer(message, text);
  },
  async ".remind"(message, [time = "", ...words]) {
    const [, count, unit] = /^(\d+)([smhd])$/.exec(time) ?? [];
    if (!count || !words.length) return answer(message, "like this: .remind 20m drink some water");
    const seconds = Math.max(count * units[unit], 15);
    await app.sendMessage({ chat_id: "me", text: words.join(" "), schedule_date: Math.floor(Date.now() / 1000) + seconds });
    await answer(message, `in ${time} in Saved Messages: ${words.join(" ")}`);
  },
  async ".last"(message, [count = 5]) {
    const lines = [];
    for await (const old of app.history(message.chat.id, Math.min(Number(count), 20))) {
      lines.push(`${old.from?.first_name ?? old.sender_chat?.title}: ${(old.text ?? old.caption ?? old.media_type ?? "").slice(0, 40)}`);
    }
    await answer(message, lines.reverse().join("\n"));
  },
};

console.log("Logged in as", me.first_name);
console.log(`Write ${Object.keys(commands).join(", ")} in any chat, Ctrl+C ends the program`);
for await (const message of app.messages()) {
  const [name, ...words] = (message.text ?? "").split(/\s+/);
  if (message.from?.id !== me.id || !Object.hasOwn(commands, name)) continue;
  try {
    await commands[name](message, words);
  } catch (error) {
    console.log("Problem:", error.message);
  }
}
