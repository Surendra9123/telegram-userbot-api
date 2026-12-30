// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { createInterface } from "node:readline";
import { setTimeout as pause } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { realpathSync } from "node:fs";
import { dirname, join } from "node:path";
import { ApiError, Client, OutcomeUnknown } from "telegram-userbot-api";

const [text] = process.argv.slice(2);
const inside = (name) => import(pathToFileURL(join(dirname(realpathSync("node_modules/telegram-userbot-api/index.js")), name)));
const note = (name, value = null) => console.log(`NOTE ${JSON.stringify([name, value])}`);
const more = { name: "a", method: "b", kind: "c", given: "d", params: "e", limit: 7 };

async function calls() {
  const { methods, shortcuts } = await inside("tables.js");
  const { wrap } = await inside("objects.js");
  const app = new Client("quiet");
  const wrong = [];
  let asked;
  let count = 0;
  app.request = async (method, params) => {
    asked = [method, params];
    return { messages: [], chats: [], members: [], total_count: 0 };
  };
  const dataFor = (all) => {
    const out = {};
    for (const [, bound] of Object.values(all)) {
      for (const path of Object.values(bound)) {
        const steps = path.split(".");
        const last = steps.pop();
        steps.reduce((at, step) => (at[step] ??= {}), out)[last] = `[${path}]`;
      }
    }
    return out;
  };
  const check = async (label, name, work, bound) => {
    const [needed, , others = []] = methods[name];
    const loose = Object.fromEntries(Object.entries(more).filter(([one]) => ![...needed, ...others, ...bound].includes(one)));
    const given = [...needed, ...others].filter((one) => !bound.includes(one)).map((one) => `<${one}>`);
    count += 1;
    asked = undefined;
    try {
      await work(...given, loose);
      const values = Object.values(asked[1]);
      const lost = [...given, ...Object.values(loose)].filter((one) => !values.includes(one));
      if (lost.length || asked[0] !== name || bound.some((one) => !String(asked[1][one]).startsWith("["))) wrong.push(`${label}: ${JSON.stringify(asked)} without ${lost}`);
    } catch (problem) {
      wrong.push(`${label}: ${problem}`);
    }
  };
  for (const name of Object.keys(methods)) await check(name, name, (...given) => app[name](...given), []);
  for (const [owner, all] of Object.entries(shortcuts)) {
    const one = wrap(dataFor(all), owner, app);
    for (const [name, [method, bound]] of Object.entries(all)) await check(`${owner}.${name}`, method, (...given) => one[name](...given), Object.keys(bound));
  }
  const message = wrap({ message_id: 5, chat: { id: 7 } }, "Message", app);
  const rich_message = { html: "<h1>x</h1>" };
  for (const [name, work] of Object.entries({ editMessageText: () => app.editMessageText(7, 5, { rich_message }), "Message.edit": () => message.edit({ rich_message }), "Message.editText": () => message.editText({ rich_message }) })) {
    await work();
    if (JSON.stringify(asked[1]) !== JSON.stringify({ chat_id: 7, message_id: 5, rich_message })) wrong.push(`${name} without text: ${JSON.stringify(asked)}`);
  }
  for (const [name, work] of Object.entries({ history: () => app.history("me", more), search: () => app.search({ chat_id: "me", ...more }), chats: () => app.chats(more), members: () => app.members("me", more) })) {
    for await (const _ of work());
    if (["name", "method", "kind", "given", "params"].some((one) => asked[1][one] !== more[one])) wrong.push(`${name}: ${JSON.stringify(asked)}`);
  }
  return [wrong, count];
}

async function killed() {
  const lines = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
  const app = new Client("killed", { sessionString: text });
  const fate = (work) => work.then((one) => one.text ?? one, (problem) => [problem instanceof OutcomeUnknown, problem instanceof ApiError, String(problem.message)]);
  await app.start();
  await app.sendMessage("me", "before");
  note("slow");
  await lines.next();
  const work = [0, 1, 2].map((n) => fate(app.sendMessage("me", `in between ${n}`)));
  await pause(300);
  note("kill");
  note("killed", await Promise.all(work));
  await lines.next();
  let after = await fate(app.sendMessage("me", "after"));
  while (after[0] === false) {
    await pause(100);
    after = await fate(app.sendMessage("me", "after"));
  }
  note("after", after);
  note("slow");
  await lines.next();
  note("cut", await fate(app.createChatInviteLink("@team_room")));
  await app.stop();
  process.exit(0);
}

if (text) await killed();
else note("calls", await calls());
