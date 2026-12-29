// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const folder = pathToFileURL(join(process.argv[2], "/"));
const filters = await import(new URL("filters.js", folder));
const { wrap } = await import(new URL("objects.js", folder));

const built = ([name, ...given]) => {
  if (["every", "any", "not"].includes(name)) return filters[name](...given.map(built));
  return given.length ? filters[name](...given) : filters[name];
};

const given = JSON.parse(readFileSync(0, "utf8"));
const cases = given.cases.map(built);
const messages = given.messages.map((message) => wrap(message, "Message", { me: { id: 1001 } }));
console.log(JSON.stringify({ rules: cases.map((test) => test.rule), fits: messages.map((message) => cases.map((test) => Boolean(test(message)))) }));
