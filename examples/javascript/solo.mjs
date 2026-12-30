// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { createInterface as questions } from "node:readline/promises";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const usual = fileURLToPath(new URL("../../source/bin/userbot_api", import.meta.url));

export function solo(folder, { program = process.env.PROGRAM ?? usual, account } = {}) {
  const child = spawn(program, ["pipe", folder], { stdio: ["pipe", "pipe", "inherit"] });
  const answers = new Map();
  const waiting = [];
  let number = 0;
  let wake = () => {};
  let ended = false;

  child.stdin.on("error", () => {});
  createInterface({ input: child.stdout }).on("line", (text) => {
    const line = JSON.parse(text);
    if (line.update) {
      waiting.push(line.update);
      wake();
    } else if (answers.has(line.id)) {
      answers.get(line.id)(line);
      answers.delete(line.id);
    } else {
      console.log("Problem:", line.description);
    }
  });
  child.on("close", () => {
    ended = true;
    wake();
    for (const answer of answers.values()) answer({ ok: false, description: "The program has ended." });
  });

  async function call(method, params = {}) {
    for (;;) {
      if (ended) throw new Error("The program has ended.");
      const id = ++number;
      const answer = await new Promise((done) => {
        answers.set(id, done);
        child.stdin.write(JSON.stringify({ id, account, method, params }) + "\n");
      });
      if (answer.ok) return answer.result;
      const wait = answer.parameters?.retry_after;
      if (!wait) throw new Error(answer.description);
      await sleep(wait * 1000);
    }
  }

  async function logIn() {
    const terminal = questions({ input: process.stdin, output: process.stdout });
    let state = await call("login", { phone_number: await terminal.question("Phone number with country code: ") });
    while (state.state !== "ready") {
      const answer = await terminal.question(state.state === "code" ? "Code: " : "Password: ");
      try {
        state = await call("login", { login: state.login, [state.state]: answer });
      } catch (error) {
        console.log("Problem:", error.message);
      }
    }
    terminal.close();
    return state.user;
  }

  async function* messages() {
    await call("receiveUpdates", { allowed_updates: ["message", "channel_post"] });
    while (!ended || waiting.length) {
      if (!waiting.length) await new Promise((done) => (wake = done));
      while (waiting.length) {
        const update = waiting.shift();
        yield update.message ?? update.channel_post;
      }
    }
  }

  const own = { call, logIn, messages, invoke: (method, params) => call(`raw/${method}`, params), close: () => child.stdin.end() };
  return new Proxy(own, { get: (all, name) => all[name] ?? (name === "then" ? undefined : (params) => call(name, params)) });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const app = solo(process.env.FOLDER ?? "solo_data");
  if (!(await app.call("admin/getAccounts")).accounts.length) await app.logIn();
  const me = await app.getMe();
  console.log("Logged in as", me.first_name);
  await app.sendMessage({ chat_id: "me", text: "Hello without a server" });
  await app.sendDocument({ chat_id: "me", document: `file://${fileURLToPath(import.meta.url)}` });

  process.on("SIGINT", app.close);
  console.log("Write .ping in any chat, Ctrl+C ends the program");
  for await (const message of app.messages()) {
    if (message.text === ".ping" && message.from?.id === me.id) {
      await app.sendMessage({ chat_id: message.chat.id, text: "pong", reply_parameters: { message_id: message.message_id } });
    }
  }
}
