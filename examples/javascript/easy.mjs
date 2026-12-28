// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_account");

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  await message.reply("pong");
});

app.onMessage(filters.me, filters.command("save"), filters.reply, async (message) => {
  await message.reply_to_message.forward("me");
  await message.delete();
});

app.onMessage(filters.me, filters.command("who"), async (message) => {
  let count = 2;
  if (message.chat.type !== "private") {
    count = 0;
    for await (const member of app.members(message.chat.id)) count++;
  }
  await message.edit(`<b>${message.chat.fullName}</b>, ${count} members`, { parse_mode: "HTML" });
});

app.onMessage(filters.privateChat, filters.incoming, filters.photo, async (message) => {
  console.log("Saved", await message.download());
});

console.log("Write .ping in any chat, Ctrl+C ends the program");
await app.run();
