// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { setTimeout as sleep } from "node:timers/promises";

export function userbot(token = process.env.TOKEN, api = process.env.API ?? "http://127.0.0.1:8090") {
  async function call(method, params = {}) {
    const isForm = params instanceof FormData;
    const request = {
      method: "POST",
      headers: isForm ? {} : { "Content-Type": "application/json" },
      body: isForm ? params : JSON.stringify(params),
    };
    for (;;) {
      const answer = await (await fetch(`${api}/user${token}/${method}`, request)).json();
      if (answer.ok) return answer.result;
      const wait = answer.parameters?.retry_after;
      if (!wait) throw new Error(answer.description);
      await sleep(wait * 1000);
    }
  }

  async function* chats(params = {}) {
    for (let offset; ; ) {
      const page = await call("getChats", { ...params, offset });
      yield* page.chats;
      if (!(offset = page.next_offset)) return;
    }
  }

  async function* history(chat_id, limit = Infinity, params = {}) {
    for (let count = 0, offset_id; count < limit; ) {
      const { messages } = await call("getChatHistory", { ...params, chat_id, offset_id, limit: Math.min(limit - count, 100) });
      if (!messages.length) return;
      yield* messages;
      count += messages.length;
      offset_id = messages.at(-1).message_id;
    }
  }

  async function* messages() {
    for (let offset = 0; ; ) {
      try {
        for (const update of await call("getUpdates", { offset, timeout: 50, allowed_updates: ["message", "channel_post"] })) {
          offset = update.update_id + 1;
          if (update.message ?? update.channel_post) yield update.message ?? update.channel_post;
        }
      } catch (error) {
        console.log("Problem:", error.message);
        await sleep(2000);
      }
    }
  }

  const own = { call, chats, history, messages, invoke: (method, params) => call(`raw/${method}`, params) };
  return new Proxy(own, { get: (all, name) => all[name] ?? (name === "then" ? undefined : (params) => call(name, params)) });
}
