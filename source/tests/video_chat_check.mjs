// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { once } from "node:events";
import { Client, filters } from "telegram-userbot-api";

const app = new Client("talker", { sessionString: process.argv[2], apiId: Number(process.env.API_ID), apiHash: process.env.API_HASH });
const note = (name, value = null) => console.log("NOTE " + JSON.stringify([name, value]));

app.onVideoChatMessage(filters.command("hello"), async (message) => {
  const sent = await message.answer("hi there");
  note("answered", [sent.message_id, sent.text, sent.chat.id, sent.from.id]);
});

app.onVideoChatMessage(async (message) => {
  note("message", [message.message_id, message.text, message.chat.title, message.from ? message.from.first_name : message.sender_chat.title, message.is_from_admin, message.paid_star_count ?? 0, (message.entities ?? []).map((e) => e.type)]);
  if (message.text === "bad") {
    note("removed", [await message.delete(), await app.deleteAllVideoChatMessages(message.chat.id, message.from.id, { report_spam: true }), await app.setVideoChatSettings(message.chat.id, { allow_messages: false })]);
  }
}, { group: 1 });

app.onVideoChatMember((member) => note("came", [member.status, member.user.first_name, member.chat.title, member.is_muted]));

app.onDeletedVideoChatMessages((what) => note("gone", [what.chat.id, what.message_ids]));

await app.start();
note("up");
await once(process.stdin, "data");
await app.stop();
process.exit(0);
