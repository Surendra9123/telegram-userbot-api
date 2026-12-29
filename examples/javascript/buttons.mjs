// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_bot", { botToken: process.env.BOT_TOKEN });
const FOOD = { pizza: 12, pasta: 9 };
const big = (name) => name[0].toUpperCase() + name.slice(1);

app.onMessage(filters.command("start"), filters.privateChat, async (message) => {
  const rows = [
    Object.keys(FOOD).map((name) => ({ text: big(name), callback_data: name, style: "success" })),
    [{ text: "Send to a friend", switch_inline_query: "pizza" }],
  ];
  await message.reply("What would you like?", { reply_markup: { inline_keyboard: rows } });
});

app.onCallbackQuery(filters.regex(/^(pizza|pasta)$/), async (query) => {
  await query.answer(`${big(query.data)} costs ${FOOD[query.data]} stars`);
  await query.editText(`${query.from.first_name} gets ${query.data}.`, { reply_markup: { inline_keyboard: [[{ text: "Pay", callback_data: `pay ${query.data}`, style: "primary" }]] } });
});

app.onCallbackQuery(filters.regex(/^pay/), async (query) => {
  const name = query.data.split(" ")[1];
  await query.answer();
  await app.sendInvoice(query.message.chat.id, big(name), "Hot and fresh", name, "XTR", [{ label: big(name), amount: FOOD[name] }]);
});

app.onPreCheckoutQuery((query) => query.answer(query.invoice_payload in FOOD, { error_message: "This is sold out" }));

app.onMessage(filters.privateChat, async (message) => {
  if (message.successful_payment) await message.reply(`Thank you! Your ${message.successful_payment.invoice_payload} is on its way.`);
});

app.onInlineQuery(async (query) => {
  const found = Object.keys(FOOD).filter((name) => name.includes(query.query.toLowerCase()));
  await query.answer(found.map((name) => ({ type: "article", id: name, title: big(name), input_message_content: { message_text: `Let's eat ${name}!` } })), { cache_time: 1 });
});

await app.run();
