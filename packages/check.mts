// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Client, filters, ApiError, type Message, type BotCommand } from "telegram-userbot-api";

const app = new Client("my_account", { apiId: 1, apiHash: "x", inOrder: true });

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  const sent: Message = await message.reply("pong");
  console.log(sent.id, message.command[0], message.fullName);
});

const list: BotCommand[] = await app.getMyCommands();
const word: string = list[0].command;
const info = await app.getChat("me");
const may: boolean | undefined = info.can_view_revenue;
for await (const one of app.history("me", { limit: 3 })) console.log(one.text, word, may);
app.onError(ApiError, (problem) => console.log(problem.description));
