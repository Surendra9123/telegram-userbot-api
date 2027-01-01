# telegram-userbot-api

Telegram **user accounts** in Node.js. A few lines are enough, with a fast program inside: nothing to compile, no other packages.

    npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v0.8.12/telegram-userbot-api-0.8.12.tgz

```js
import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_account");

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  await message.reply("pong");
});

await app.run();
```

Save it as `bot.mjs` and start it with `node bot.mjs`. The first start asks for your `api_id` and `api_hash` from [my.telegram.org](https://my.telegram.org), your phone number and the code. After that it starts by itself. Write `.ping` in any chat.

```js
await app.sendMessage("me", "Hello");
await app.sendPhoto("@friend", "cat.jpg", { caption: "My cat" });
for await (const message of app.history("@telegram", { limit: 200 })) console.log(message.text);
```

If nothing but one simple thing should happen, no function is needed. This runs completely inside the program, without a line of JavaScript:

```js
app.onMessage(filters.chat("@news"), filters.contains("sale")).forward("me");
app.onCall().decline().send("I cannot talk now, please write to me.");
```

There are [handlers](https://surendra9123.github.io/telegram-userbot-api/javascript/handlers/) for messages, albums, reactions, stories, calls, join requests and more. What fits none of your filters never reaches JavaScript, so even a very busy account needs little of the computer.

**Bots** work the same way, with the token of the bot, buttons, inline mode and payments: `new Client("my_bot", { botToken: "…" })`.

Types for TypeScript are included. Works on Linux, Windows and macOS with Node.js 20.19 or newer.

[Guide](https://surendra9123.github.io/telegram-userbot-api/javascript/) · [Handlers](https://surendra9123.github.io/telegram-userbot-api/javascript/handlers/) · [All methods](https://surendra9123.github.io/telegram-userbot-api/javascript/methods/) · [Source](https://github.com/Surendra9123/telegram-userbot-api)

The folder `my_account` contains your login. Keep it like a password. Telegram bans accounts that send in bulk or write to many strangers.
