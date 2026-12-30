---
title: JavaScript
description: Install the npm package, log in and write the first program
nav_order: 1.2
---

# JavaScript

The package brings the finished program along. There is nothing to compile, no server to start and no other package to install. It works on Linux, Windows and macOS with Node.js 20.19 or newer. Types for TypeScript are included.

```bash
npm install https://github.com/Surendra9123/telegram-userbot-api/releases/download/v0.7.0/telegram-userbot-api-0.7.0.tgz
```

## The first program

Save this as `bot.mjs`:

```js
import { Client, filters } from "telegram-userbot-api";

const app = new Client("my_account");

app.onMessage(filters.me, filters.command("ping"), async (message) => {
  await message.reply("pong");
});

await app.run();
```

Start it with `node bot.mjs`. The first time it asks for

1. `api_id` and `api_hash`, which you get at [my.telegram.org](https://my.telegram.org) under "API development tools"
2. your phone number, the code Telegram sends you, and your two-step password if you have one

Then write `.ping` in any chat. Ctrl+C ends the program. From the second start on it asks nothing.

{: .warning }
The folder `my_account` contains your login. Whoever has it can use your account. Never open the same account with a copy of the folder on two computers, Telegram then logs it out.

## Send

```js
await app.sendMessage("me", "Hello");
await app.sendMessage("@friend", "<b>Bold</b> and <a href='https://example.com'>a link</a>", { parse_mode: "HTML" });
await app.sendPhoto("@friend", "cat.jpg", { caption: "My cat" });
await app.sendDocument("me", { data: Buffer.from("some text"), name: "notes.txt" });
await app.stop();
```

First come the values a method always needs, then an object with everything else. `"me"` is the chat with yourself, "Saved Messages". A chat is a number, a `"@username"` or a link such as `"https://t.me/telegram"`. A file is a path, an address on the web, a `Buffer`, a `Buffer` with a name or a `file_id`.

The first call starts the client, `stop()` ends it. `app.run(async (app) => { … })` does both.

Text is sent as it is. For formatting give `parse_mode`, or once for everything: `new Client("my_account", { parseMode: "HTML" })`. Also possible: `"MarkdownV2"`.

## Receive

First any number of filters, which must all fit, then the function:

```js
app.onMessage(filters.privateChat, filters.incoming, filters.photo, async (message) => {
  const path = await message.download();
  await message.reply(`Saved as ${path}`);
});
```

Only the first handler whose filters fit gets the message. If nothing but one simple thing should happen, no function is needed, and nothing answers faster:

```js
app.onMessage(filters.me, filters.command("ping")).reply("pong");
app.onMessage(filters.chat("@news"), filters.contains("sale")).forward("me");
```

There are handlers for edited and deleted messages, albums, reactions, stories, typing, calls, join requests and [much more](handlers.md). The same page explains groups, questions with `ask`, errors, and handlers in several files.

Messages that arrive while your program is not running are handed over at the next start. `{ skipUpdates: true }` leaves them out.

### Filters

| Filter | Fits |
|---|---|
| `me`, `incoming` | Written by you, written by others. |
| `privateChat`, `group`, `channel` | The kind of chat. |
| `chat("@name")`, `user([123, "@name"])` | Certain chats, certain people. |
| `command("ping")` | `.ping` and `/ping`, the words are then in `message.command`. |
| `command("ping", "!")` | `!ping` |
| `regex(/(\d+) euros/)` | The result is then in `message.matches`. |
| `contains(["sale", "discount"])` | One of these words is somewhere in the text. |
| `field("document.mime_type", "application/pdf")` | Any field, with one of these values. |
| `create(function)` | Your own function says yes. |
| `text`, `caption`, `photo`, `video`, `audio`, `voice`, `document`, `animation`, `sticker`, `videoNote`, `location`, `venue`, `contact`, `poll`, `dice`, `media`, `mediaGroup` | The content. |
| `reply`, `quote`, `forwarded`, `edited`, `mentioned`, `bot`, `viaBot`, `senderChat`, `forum`, `topic`, `linkedChannel`, `mediaSpoiler` | Other properties. |
| `service`, `newChatMembers`, `leftChatMember`, `newChatTitle`, `newChatPhoto`, `pinnedMessage` | Messages of Telegram about the chat. |

`filters.any(a, b)` fits if one of them does, `filters.not(a)` if it does not. A function works as a filter too: `(message) => message.text === "hi"`.

### What a message can do

`reply`, `replyPhoto`, `replyVideo`, `replyDocument`, `replyAudio`, `replyVoice`, `replySticker`, `replyMediaGroup`, `answer` (without a quote), `edit`, `editCaption`, `editMedia`, `delete`, `forward("me")`, `copy("me")`, `copyMediaGroup("me")`, `pin`, `unpin`, `react("👍")`, `read`, `click`, `vote`, `stopPoll`, `translate`, `transcribe`, `ask`, `download`.

A chat, a person, a story, a call and the others have such methods too, for example `message.chat.mute()` or `message.from.block()`.

`console.log(message)` shows everything that is in it. The names are the ones of the [Bot API](https://core.telegram.org/bots/api#message).

## Read chats

```js
for await (const message of app.history("@telegram", { limit: 200 })) console.log(message.date, message.text);

for await (const message of app.search({ chat_id: "@telegram", query: "premium", limit: 20 })) console.log(message.id, message.text);

for await (const one of app.chats()) console.log(one.chat.id, one.chat.fullName);

for await (const member of app.members("@my_group")) console.log(member.user.fullName);
```

They fetch page by page. Without `limit` they go on to the end.

## All methods

Every method of this API is there with its own name: [getChatHistory](user-methods.md) is `app.getChatHistory(…)`, [sendPoll](bot-methods.md) is `app.sendPoll(…)`. Your editor shows them with all parameters. What comes back is explained under [Types](types.md), with the same names: `message.chat.title`. [Any other method of Telegram](raw.md) works with `invoke`:

```js
await app.invoke("messages.getHistory", { peer: "@telegram", limit: 3 });
```

## Errors

```js
import { ApiError } from "telegram-userbot-api";

try {
  await app.sendMessage("@nobody", "Hello");
} catch (problem) {
  if (!(problem instanceof ApiError)) throw problem;
  if (problem.retryAfter) console.log("Telegram wants a break of", problem.retryAfter, "seconds");
  else console.log(problem.code, problem.description);
}
```

If Telegram asks for a break of up to 60 seconds, the call waits and tries again by itself. Change this with `sleepThreshold`.

One error is special: `OutcomeUnknown`, a kind of `ApiError`. The connection or the program inside broke off after the request was on its way, so nobody can say whether it was carried out. Look before you repeat it, or a message may be sent twice.

An error in a handler is printed and the program goes on. After an outage it connects again by itself and fetches what was missed.

## Settings of the client

| Setting | Usual value | |
|---|---|---|
| `apiId`, `apiHash` | asked for at the first start | also from the environment as `API_ID` and `API_HASH` |
| `botToken` | | logs in a [bot](bots.md) |
| `phoneNumber`, `password` | asked for | for a login without questions, only the code is still needed |
| `sessionString` | | go on with a login of a user or bot, [taken from here](login.md#take-a-login-with-you), Pyrogram, Kurigram or Telethon. Stop the old program first |
| `proxy`, `transport` | those in the settings | one [proxy](proxies.md) or several |
| `testMode` | `false` | log in on Telegram's test servers |
| `parseMode` | plain text | `"HTML"` or `"MarkdownV2"` |
| `skipUpdates` | `false` | leave out what arrived while the program was not running |
| `sleepThreshold` | `60` | the longest break in seconds that is waited for by itself |
| `inOrder` | `false` | the messages of a chat [one after the other](handlers.md#one-after-the-other) |
| `workdir` | the current folder | [where the folder of the account is](#where-login-and-files-are) |
| `downloadDir` | `downloads` in the current folder | where `download()` puts files |
| `plugins` | | a folder with files full of [handlers](handlers.md#several-files) |

Everything else, such as limits and the log, can be written into `my_account/.env`, see [Settings](settings.md). To see what the client does, look into its [log](logs.md).

## Where login and files are

Both can be anywhere:

```js
const app = new Client("shop", { workdir: "/data/logins", downloadDir: "/data/files" });
const other = new Client("~/logins/other");

await app.download(message); // /data/files/photo.jpg
await app.download(message, "today/"); // /data/files/today/photo.jpg
await app.download(message, "/tmp/first.jpg"); // /tmp/first.jpg
```

The folder of the account, here `/data/logins/shop`, holds everything that belongs to the login. While the program is stopped you can move it to another place or another computer. Never use a copy at the same time as the first one, Telegram ends such a login.

Without `downloadDir` a relative path counts from the current folder.

For several accounts create several clients, each with its own name.

{: .warning }
Telegram bans accounts that send in bulk or write to many strangers. See [Limits](behaviour.md#limits).
