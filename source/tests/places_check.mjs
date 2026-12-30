// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Client } from "telegram-userbot-api";

const [name, given, paths] = [process.argv[2], JSON.parse(process.argv[3]), JSON.parse(process.argv[4])];
const app = new Client(name, given);
await app.start();
const sent = await app.sendDocument("me", "photo.jpg");
const found = [];
for (const path of paths) found.push(await app.download(sent, path || undefined));
console.log("NOTE " + JSON.stringify(["done", [app.me.id, found]]));
await app.stop();
