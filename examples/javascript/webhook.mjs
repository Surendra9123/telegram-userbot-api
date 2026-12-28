// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { randomBytes } from "node:crypto";
import { createServer } from "node:http";

const API = process.env.API ?? "http://127.0.0.1:8090";
const TOKEN = process.env.TOKEN;
const PORT = Number(process.env.PORT ?? 9000);
const SECRET = randomBytes(24).toString("base64url");

async function call(method, params = {}) {
  const request = { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(params) };
  const answer = await (await fetch(`${API}/user${TOKEN}/${method}`, request)).json();
  if (!answer.ok) throw new Error(answer.description);
  return answer.result;
}

const me = await call("getMe");

const server = createServer(async (request, response) => {
  const parts = [];
  for await (const part of request) parts.push(part);
  if (request.headers["x-telegram-bot-api-secret-token"] !== SECRET) return response.writeHead(403).end();
  const { message } = JSON.parse(Buffer.concat(parts));
  if (message?.text === ".ping" && message.from?.id === me.id) {
    const reply_parameters = { message_id: message.message_id };
    response.setHeader("Content-Type", "application/json");
    return response.end(JSON.stringify({ method: "sendMessage", chat_id: message.chat.id, text: "pong", reply_parameters }));
  }
  response.end();
});

server.listen(PORT, "127.0.0.1", async () => {
  await call("setWebhook", { url: `http://127.0.0.1:${PORT}/`, secret_token: SECRET });
  console.log("Write .ping in any chat, Ctrl+C ends the program");
});

process.once("SIGINT", async () => {
  await call("deleteWebhook");
  process.exit();
});
