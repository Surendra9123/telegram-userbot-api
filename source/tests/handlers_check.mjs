// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const [, , place, way] = process.argv;
const library = pathToFileURL(place).href;
const { ApiError, Client, StopPropagation, TimeoutError, filters } = await import(library);
mkdirSync("add_ons/deep", { recursive: true });
writeFileSync("add_ons/first.mjs", `
import { filters } from ${JSON.stringify(library)};
export default (app) => {
  const plugged = (message, client) => message.answer("plugin of " + client.me.first_name + ": " + message.text);
  app.onMessage(filters.command("plugin"), plugged).onEditedMessage(plugged);
  app.onMessage(filters.command("quick")).reply("<i>{from.first_name}</i> & co");
};
`);
writeFileSync("add_ons/deep/second.js", `
export default (app) => app.onMessage((message) => message.text === "/deep", (message) => message.answer("deep plugin"), { group: 2 });
`);
writeFileSync("add_ons/package.json", '{"type":"module"}');
writeFileSync("add_ons/off.mjs", "process.exit(9)");

const app = new Client("data", { apiId: 12345, apiHash: "0123456789abcdef".repeat(2), parseMode: "HTML", plugins: { root: "add_ons", exclude: ["off"] } });
const note = (...words) => console.log("NOTE", ...words.map((word) => (typeof word === "string" ? word : JSON.stringify(word))));
const rest = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));

const friends = filters.user();
const friend = (message) => note("friend", message.from.first_name);

app
  .onStart(async (client) => note("start", (await client.getMe()).first_name))
  .onStop(async (client) => {
    await client.sendMessage("me", "stopping");
    note("stop");
  })
  .onConnect(() => note("up"))
  .onDisconnect((client) => note("down", client === app))
  .onError(RangeError, (problem, what) => note("KeyError", '"missing"', what.text))
  .onError(SyntaxError, () => note("zero ZeroDivisionError"))
  .onError(ApiError, (problem) => note("ApiError", problem.message))
  .onMessage(filters.user("cleo_c"), (message) => message.text === "/groups" && message.stopPropagation(), { group: -1 })
  .onMessage(filters.command("groups"), (message) => {
    note("first", message.command);
    message.continuePropagation();
  })
  .onMessage(filters.command("groups"), async (message) => note("second", message.command))
  .onMessage(filters.command("groups"), () => note("wrong"))
  .onMessage(
    filters.regex(/^\/(gr)oups/),
    (message) => {
      note("later", message.matches[1]);
      throw new StopPropagation();
    },
    { group: 1 },
  )
  .onMessage(filters.command("groups"), () => note("wrong"), { group: 2 })
  .onMessage(filters.command("key"), () => {
    throw new RangeError("missing");
  })
  .onMessage(filters.command("zero"), async () => {
    throw new SyntaxError("x");
  })
  .onMessage(filters.command("name"), async (message) => {
    const answer = await message.ask("your name?", filters.text, { timeout: 20 });
    const again = await message.chat.ask(`and your age, ${answer.text}?`);
    await message.answer(`${answer.text} is ${again.text}`);
  })
  .onMessage(filters.command("later"), async (message, client) => {
    try {
      await message.ask("quick!", { timeout: 0.3 });
    } catch (problem) {
      assert(problem instanceof TimeoutError);
      await message.answer(problem.message);
    }
    const answer = await client.ask(message.chat.id, "again?", filters.not(filters.command("no")));
    await answer.reply("thanks");
  })
  .onChatAction((action) => action.action === "typing", (action) => note("typing", action.from.first_name, action.chat.title))
  .onUpdate("user_status", (what) => note("status", what.user.first_name, what.status))
  .onDeletedMessages(filters.chat("team_room"), (what) => note("deleted", what.message_ids))
  .onMessage(filters.command("friend"), friends, friend)
  .onMessage(filters.command("add"), () => {
    friends.add("@Ben_B");
    note("added");
  })
  .onMessage(filters.command("remove"), () => {
    friends.remove(1002, "ben_b");
    app.removeHandler(friend);
    note("removed");
  })
  .onMessage(filters.command("once"), () => {
    const extra = () => {
      note("extra");
      app.removeHandler(extra);
    };
    app.onMessage(filters.command("extra"), extra, { group: 5 });
    note("one more");
  });

const slow = filters.create(async (message, client) => {
  await rest(0.01);
  return client === app && message.text.startsWith("slow");
});
app.onMessage(filters.command("auto")).reply("<b>{text}</b> by {from.first_name}").forward([1003, "me"]);
app.onMessage(filters.text, slow, filters.privateChat).reply("found it").call("sendMessage", { chat_id: "{chat.id}", text: "{text}!" });
app.onMessage(filters.command("wrong")).reply("x").call("sendMessage", { chat_id: "@nobody_there", text: "x" });
app.onAlbum().copy("@cleo_c");
app.onMessage(filters.command("like")).react("\u{1f44d}");
app.onMessage(
  filters.command("like"),
  async (message) => {
    await message.react(["\u{1f525}"], { is_big: true });
    await message.react({ type: "emoji", emoji: "\u{1f601}" });
    await message.react({ reaction: "\u2764" });
    await message.react();
  },
  { group: 1 },
);

for (const wrong of [() => app.onMessage(filters.text).replyPhoto(Buffer.from("bytes")), () => app.onMessage(filters.text).replyPhoto(new Blob(["bytes"])), () => app.onMessage(5, note), () => app.onStart()]) {
  try {
    wrong();
    note("no error");
  } catch (problem) {
    note(problem.constructor.name);
  }
}
note("threads True");

if (way === "sync") await app.run();
else {
  await app.start();
  const heard = await app.listen(filters.command("listen"));
  await heard.reply("heard");
  await app.ask("@nobody_there", "x").catch((problem) => note(problem.message));
  const answers = await Promise.all(["@ben_b", "@cleo_c"].map((who) => app.ask(who, "all?")));
  note(answers.map((one) => one.text));
  assert.equal((await app.ask("me", "to me")).text, "from me");
  note("done");
  await app.listen(filters.command("end"));
  await app.stop();
}
note("over");
