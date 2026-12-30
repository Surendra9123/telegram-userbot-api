// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Client } from "telegram-userbot-api";

const app = new Client("somebody else", { sessionString: process.argv[2] });
await app.start();
const sent = await app.sendMessage("@ben_b", "with JavaScript");
console.log("NOTE " + JSON.stringify(["done", [app.me.id, app.me.is_bot, sent.text, await app.exportSessionString()]]));
await app.stop();
