// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { setTimeout as sleep } from "node:timers/promises";

const API = process.env.API ?? "http://127.0.0.1:8090";
const TOKEN = process.env.TOKEN;

async function call(method, params = {}) {
  const isForm = params instanceof FormData;
  const request = {
    method: "POST",
    headers: isForm ? {} : { "Content-Type": "application/json" },
    body: isForm ? params : JSON.stringify(params),
  };
  for (;;) {
    const answer = await (await fetch(`${API}/user${TOKEN}/${method}`, request)).json();
    if (answer.ok) return answer.result;
    const wait = answer.parameters?.retry_after;
    if (!wait) throw new Error(answer.description);
    await sleep(wait * 1000);
  }
}

async function onMessage(message) {
  if (message.text === ".ping" && message.from?.id === me.id) {
    await call("sendMessage", { chat_id: message.chat.id, text: "pong", reply_parameters: { message_id: message.message_id } });
  }
}

const me = await call("getMe");
console.log("Logged in as", me.first_name);

await call("sendMessage", { chat_id: "me", text: "Hello from <b>JavaScript</b>", parse_mode: "HTML" });

const form = new FormData();
form.append("chat_id", "me");
form.append("caption", "A file from JavaScript");
form.append("document", new Blob(["Hello from JavaScript\n"]), "hello.txt");
await call("sendDocument", form);

console.log("Write .ping in any chat, Ctrl+C ends the program");
let offset = 0;
for (;;) {
  try {
    for (const update of await call("getUpdates", { offset, timeout: 50 })) {
      offset = update.update_id + 1;
      if (update.message) await onMessage(update.message);
    }
  } catch (error) {
    console.log("Problem:", error.message);
    await sleep(2000);
  }
}
