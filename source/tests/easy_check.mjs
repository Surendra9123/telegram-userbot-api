// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { ApiError, Client, filters } from "telegram-userbot-api";

const keys = { apiId: 12345, apiHash: "0123456789abcdef".repeat(2) };
const app = new Client("my_account", { ...keys, parseMode: "HTML", sleepThreshold: 3 });
const own = fileURLToPath(import.meta.url);

app
  .onMessage(filters.command("ping"), filters.incoming, filters.privateChat, async (message) => {
    const sent = await message.reply(`<b>pong</b> ${message.command.slice(1).join(" ")}`);
    assert.deepEqual([sent.text, sent.chat.id, sent.reply_to_message.id, sent.entities[0].type], ["pong a b", 1002, message.id, "bold"]);
    assert.deepEqual([message.from.first_name, message.chat.fullName, message.isMine], ["Ben", "Ben", false]);
    await sent.edit("<i>edited</i>");
  })
  .onMessage(filters.command(["slow", "late"], "!"), filters.not(filters.group), async (message, client) => {
    assert.equal(client, app);
    const sent = await message.answer("one");
    assert.equal((await client.getChat("@ben_b")).id, 1002);
    await sent.delete();
    await message.reply("two");
  })
  .onMessage(filters.regex(/^number (\d+)$/), filters.user("@Ben_B"), filters.chat([1, 1002]), filters.not(filters.user("me")), (message) => message.answer(String(Number(message.matches[1]) + 1)))
  .onMessage(filters.command("break"), () => {
    throw new Error("broken on purpose");
  })
  .onMessage(filters.command("nothing"), filters.photo, (message) => message.reply("wrong"))
  .onEditedMessage((message) => message.text === "changed", (message) => message.reply("seen the change"))
  .onDeletedMessages((what) => console.log("DELETED", JSON.stringify(what.message_ids), what.chat.title))
  .onMessage(filters.command("end"), async (message) => {
    await message.reply("bye");
    await app.stop();
  });

const hello = await app.sendMessage("me", "<b>Hello</b>");
assert.deepEqual([app.me.id, app.me.fullName, hello.text, hello.entities[0].length, hello.from.id], [1001, "Anna", "Hello", 5, 1001]);
assert.equal(hello.photo, undefined);
assert.equal(JSON.parse(JSON.stringify(hello)).text, "Hello");

const document = await app.sendDocument("me", own, { caption: "<i>this file</i>" });
assert.deepEqual([document.document.file_name, document.document.file_size, document.caption], ["easy_check.mjs", readFileSync(own).length, "this file"]);
const [first, second] = [await document.download(), await app.download(document)];
assert.deepEqual([basename(first), basename(second)], ["easy_check.mjs", "easy_check (1).mjs"]);
assert.deepEqual(readFileSync(first), readFileSync(own));
assert.equal((await app.sendDocument("me", { data: Buffer.from("some text"), name: "notes.txt" })).document.file_name, "notes.txt");
assert.equal(readFileSync(await app.download(await app.sendDocument("me", Buffer.from("only bytes")), "new/place/x.bin"), "utf8"), "only bytes");
const both = await app.sendMediaGroup("me", [{ type: "document", media: own, caption: "<b>1</b>" }, { type: "document", media: Buffer.from("2") }]);
assert.deepEqual(both.map((one) => one.document.file_size), [readFileSync(own).length, 1]);

await assert.rejects(app.sendMessage("@nobody_there", "x"), (problem) => problem instanceof ApiError && problem.message.includes("chat not found"));
await assert.rejects(app.sendPhoto("me", "no_such_file.jpg"), /wrong file identifier/);
await assert.rejects(app.download(hello), /no file/);
await assert.rejects(app.sendMessage("me"), /text is missing/);

const lines = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
console.log("WAIT 2");
await lines.next();
const began = Date.now();
await app.sendMessage("me", "after a flood wait");
assert(Date.now() - began > 1500);
console.log("WAIT 9");
await lines.next();
await assert.rejects(app.sendMessage("me", "x"), (problem) => problem.retryAfter === 9);

assert.equal((await app.invoke("users.getUsers", { id: ["me"] }))[0].first_name, "Anna");
const several = await Promise.all(Array.from({ length: 30 }, (_, n) => app.sendMessage("me", String(n))));
assert.deepEqual(several.map((one) => Number(one.text)), Array.from({ length: 30 }, (_, n) => n));
assert.equal((await app.getUsers("@ben_b"))[0].first_name, "Ben");
const chats = [];
for await (const one of app.chats()) chats.push(one.chat.id);
assert(chats.length > 0);
const texts = [];
for await (const message of app.history("@team_room", { limit: 130 })) texts.push(message.text);
assert.deepEqual(texts, Array.from({ length: 130 }, (_, n) => `line ${149 - n}`));
const found = [];
for await (const message of app.search({ chat_id: "@team_room", query: "line 14", limit: 5 })) found.push(message.text);
assert.deepEqual(found, ["line 149", "line 148", "line 147", "line 146", "line 145"]);
const names = [];
for await (const member of app.members("@team_room")) names.push(member.user.fullName);
assert.deepEqual(names.sort(), ["Anna", "Ben"]);

console.log("READY");
await app.run();
const again = new Client("my_account", { ...keys, skipUpdates: true });
await again.run(async (client) => assert.equal(client.me.id, 1001));
console.log("END");
process.exit();
