// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { once } from "node:events";
import { setTimeout as pause } from "node:timers/promises";
import { Client, filters } from "telegram-userbot-api";

const [text, way] = process.argv.slice(2);
const app = new Client(way, { sessionString: text, inOrder: way !== "usual" });
const note = (name, value = null) => process.stdout.write(`NOTE ${JSON.stringify([name, value])}\n`);

app.onMessage(filters.incoming, filters.regex("^order"), async (message) => note("asked", (await message.ask("Which size?", (answer) => answer.text.length === 1, { timeout: 20 })).text));
app.onMessage(filters.incoming, filters.regex("^hurry"), (message) => message.ask("Quick?", { timeout: 0.5 }).then((answer) => note("hurried", answer.text), (problem) => note("hurried", problem.name)));
app.onMessage(filters.incoming, async (message) => {
  await pause({ slow: 1000, long: 3000 }[message.text] ?? Math.random() * 20);
  note("got", [message.chat.id, message.text]);
});

await app.start();
note("up");
await once(process.stdin, "data");
await app.stop();
await pause(3500);
note("down");
process.exit(0);
