// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Bot, InputFile } from "grammy";

const bot = new Bot(process.env.TOKEN, { client: { apiRoot: process.env.API ?? "http://127.0.0.1:8090" } });

bot.on("message:text", async (context) => {
  if (context.message.text === ".ping" && context.from?.id === bot.botInfo.id) {
    await context.reply("pong", { reply_parameters: { message_id: context.message.message_id } });
  }
});

bot.catch((error) => console.log("Problem:", error.message));

await bot.init();
console.log("Logged in as", bot.botInfo.first_name);
await bot.api.sendMessage("me", "Hello from <b>grammY</b>", { parse_mode: "HTML" });
await bot.api.sendDocument("me", new InputFile(Buffer.from("Hello from grammY\n"), "hello.txt"), { caption: "A file from grammY" });

process.once("SIGINT", () => bot.stop());
console.log("Write .ping in any chat, Ctrl+C ends the program");
await bot.start();
