// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { createInterface } from "node:readline";
import { Client } from "telegram-userbot-api";

for await (const line of createInterface({ input: process.stdin })) {
  const { folder, session_string, proxy, first: [first, ...values] = ["start"] } = JSON.parse(line);
  const app = new Client(folder, { sessionString: session_string, proxy, apiId: 12345, apiHash: "0123456789abcdef".repeat(2) });
  const began = Date.now();
  let [name, problem] = [null, null];
  try {
    await app[first.replace(/_(\w)/g, (_, letter) => letter.toUpperCase())](...values);
    name = app.me.first_name;
    await app.stop();
  } catch (e) {
    problem = [e.name, e.message, e.proxyRefused];
  }
  console.log("NOTE " + JSON.stringify(["start", [name, problem, (Date.now() - began) / 1000]]));
}
