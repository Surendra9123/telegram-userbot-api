// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { ApiError, Client, TimeoutError, filters } from "telegram-userbot-api";

const app = new Client("my_account");
const mine = filters.me;
const watched = filters.chat();

app.onMessage(mine, filters.command("ping")).reply("pong");
app
  .onMessage(mine, filters.command("save"), filters.reply)
  .call("forwardMessage", { chat_id: "me", from_chat_id: "{chat.id}", message_id: "{reply_to_message.message_id}" })
  .delete();
app.onMessage(watched).forward("me");
app.onMessageReaction().call("sendMessage", { chat_id: "me", text: "{user.first_name} reacted to your message in {chat.title}{chat.first_name}" });

app.onStart((client) => console.log(`${client.me.fullName} is ready. Write .ping, .save, .watch or .order in any chat, Ctrl+C ends the program`));

app.onMessage(mine, filters.command("watch"), async (message) => {
  watched.add(message.chat.id);
  await message.edit("New messages of this chat are now forwarded to Saved Messages");
});

app.onMessage(filters.command("order"), filters.privateChat, async (message) => {
  try {
    const what = await message.ask("What do you want?", filters.text, { timeout: 60 });
    const count = await message.ask(`How many times ${what.text}?`, filters.regex(/^\d+$/), { timeout: 60 });
    await message.answer(`${count.matches[0]} times ${what.text}, thank you!`);
  } catch (problem) {
    if (!(problem instanceof TimeoutError)) throw problem;
    await message.answer("Maybe another time");
  }
});

app.onDeletedMessages(filters.any(filters.group, filters.channel), (update) => console.log(update.message_ids.length, "messages were deleted in", update.chat?.title));

app.onNewLogin((update) => console.log("Somebody has logged in to your account:", update.device, update.location));

app.onError(ApiError, (problem) => console.log("Telegram says:", problem.description));

await app.run();
