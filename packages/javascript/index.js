// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, extname, join, resolve } from "node:path";
import { ApiError, Engine } from "./engine.js";
import * as filters from "./filters.js";
import { addMethods, wrap, withStyle } from "./objects.js";
import { Terminal } from "./terminal.js";

const NEW = ["message", "channel_post"];
const EDITED = ["edited_message", "edited_channel_post"];
const DELETED = ["deleted_messages"];
const ENDINGS = { photo: "jpg", video: "mp4", animation: "mp4", video_note: "mp4", audio: "mp3", voice: "ogg", sticker: "webp" };
const WITH_FILES = ["document", "photo", "video", "animation", "audio", "voice", "video_note", "sticker"];
const WHERE = "https://my.telegram.org";
const WAYS = { app: "in your Telegram app", sms: "by SMS", call: "by a phone call", emailcode: "by email" };

const cleanName = (name) => (name ?? "").split(/[\\/]/).pop().replace(/[\x00-\x1f<>:"|?*]/g, "_").replace(/^\.+/, "").trim().slice(0, 200);

function fileIn(what) {
  if (typeof what === "string") return [what, "file"];
  for (const kind of WITH_FILES) {
    const file = Array.isArray(what[kind]) ? what[kind].at(-1) : what[kind];
    if (file) {
      const stamp = new Date((what.date ?? Date.now() / 1000) * 1000).toISOString().slice(0, 19).replace("T", "_").replaceAll(":", "-");
      return [file.file_id, cleanName(file.file_name) || `${kind}_${stamp}.${ENDINGS[kind] ?? "bin"}`];
    }
  }
  if (what.file_id) return [what.file_id, cleanName(what.file_name) || "file"];
  throw new ApiError("there is no file in this message");
}

function freePlace(path) {
  const end = extname(path);
  const start = join(dirname(path), basename(path, end));
  let found = path;
  for (let number = 1; existsSync(found); number++) found = `${start} (${number})${end}`;
  return found;
}

const isFolder = (path) => existsSync(path) && statSync(path).isDirectory();

export class Client {
  #engine;
  #starting;
  #account;
  #handlers = [];
  #heard = "";
  #ended;
  #end = () => {};

  constructor(name = "my_account", { apiId, apiHash, phoneNumber, password, sessionString, parseMode, skipUpdates = false, sleepThreshold = 60, workdir = "." } = {}) {
    Object.assign(this, { name, apiId, apiHash, phoneNumber, sessionString, parseMode, skipUpdates, sleepThreshold });
    Object.defineProperty(this, "password", { value: password });
    this.folder = resolve(workdir, name);
    this.me = undefined;
  }

  async ask(method, params = {}, kind = "") {
    await this.start();
    return wrap(await this.#engine.ask(method, withStyle(method, params, this.parseMode), this.#account), kind, this);
  }

  call(method, params) {
    return this.ask(method, params);
  }

  invoke(method, params) {
    return this.ask(`raw/${method}`, params);
  }

  async *#pages(method, kind, name, step, limit, params, goOn) {
    for (let count = 0; ; ) {
      const page = await this.ask(method, { ...params, limit: limit ? Math.min(limit - count, step) : step }, kind);
      const found = page[name] ?? [];
      yield* limit ? found.slice(0, limit - count) : found;
      count += found.length;
      if (!found.length || (limit && count >= limit) || !goOn(page, found)) return;
    }
  }

  history(chat_id, { limit = 0, ...more } = {}) {
    const params = { chat_id, ...more };
    return this.#pages("getChatHistory", "Messages", "messages", 100, limit, params, (_, found) => (params.offset_id = found.at(-1).message_id));
  }

  search({ limit = 0, ...more } = {}) {
    const params = { ...more };
    const goOn = (page, found) => (params.chat_id ? (params.offset_id = found.at(-1).message_id) : (params.offset = page.next_offset));
    return this.#pages("searchMessages", "Messages", "messages", 100, limit, params, goOn);
  }

  chats({ limit = 0, ...more } = {}) {
    const params = { ...more };
    return this.#pages("getChats", "Chats", "chats", 100, limit, params, (page) => (params.offset = page.next_offset));
  }

  members(chat_id, { limit = 0, ...more } = {}) {
    const params = { chat_id, offset: 0, ...more };
    return this.#pages("getChatMembers", "ChatMembers", "members", 200, limit, params, (page, found) => (params.offset += found.length) < page.total_count);
  }

  async download(what, path) {
    const [file_id, name] = fileIn(what);
    let target = path ?? "downloads";
    if (!path || /[\\/]$/.test(path) || isFolder(path)) target = freePlace(join(target, name));
    target = resolve(target);
    mkdirSync(dirname(target), { recursive: true });
    await this.ask("downloadFile", { file_id, path: target });
    return target;
  }

  onMessage(...given) {
    return this.onUpdate(NEW, ...given);
  }

  onEditedMessage(...given) {
    return this.onUpdate(EDITED, ...given);
  }

  onDeletedMessages(...given) {
    return this.onUpdate(DELETED, ...given);
  }

  onUpdate(kinds, ...given) {
    const handler = given.pop();
    if (typeof handler !== "function" || given.some((test) => typeof test !== "function")) throw new TypeError("give filters and then the function for the message");
    this.#handlers.push({ kinds: [kinds].flat(), tests: given, handler });
    if (this.#engine) this.#listen();
    return this;
  }

  #listen(again = false) {
    const wanted = [...new Set(this.#handlers.flatMap((one) => one.kinds))].sort();
    if (!wanted.length || (!again && wanted.join() === this.#heard)) return;
    this.#heard = wanted.join();
    this.#engine.ask("receiveUpdates", { allowed_updates: wanted }, this.#account).catch((problem) => {
      if (this.#engine) console.error("No updates:", problem.message);
    });
  }

  #take(update) {
    const kind = Object.keys(update).find((name) => name !== "update_id");
    const what = wrap(update[kind], [...NEW, ...EDITED].includes(kind) ? "Message" : DELETED.includes(kind) ? "DeletedMessages" : "Object", this);
    for (const { kinds, tests, handler } of this.#handlers) {
      try {
        if (!kinds.includes(kind) || !tests.every((test) => test(what))) continue;
      } catch (problem) {
        console.error("A filter has failed:", problem);
        continue;
      }
      Promise.resolve()
        .then(() => handler(what, this))
        .catch((problem) => console.error("A handler has failed:", problem));
      return;
    }
  }

  start() {
    this.#starting ??= this.#start().catch((problem) => {
      this.#starting = undefined;
      throw problem;
    });
    return this.#starting;
  }

  async #start() {
    mkdirSync(this.folder, { recursive: true, mode: 0o700 });
    if (!existsSync(join(this.folder, ".gitignore"))) writeFileSync(join(this.folder, ".gitignore"), "*\n");
    const terminal = new Terminal();
    let engine;
    try {
      const keys = await this.#keys(terminal);
      engine = new Engine(this.folder, keys, this.sleepThreshold, (update) => this.#take(update), () => this.#listen(true));
      await this.#enter(engine, terminal);
      if (this.skipUpdates) {
        const waiting = await engine.ask("getUpdates", { offset: -1, limit: 1, timeout: 0 }, this.#account);
        if (waiting.length) await engine.ask("getUpdates", { offset: waiting[0].update_id + 1, timeout: 0 }, this.#account);
      }
    } catch (problem) {
      await engine?.stop();
      throw problem;
    } finally {
      terminal.close();
    }
    this.#engine = engine;
    this.#ended = new Promise((done) => (this.#end = done));
    this.#listen();
    return this;
  }

  async #keys(terminal) {
    const given = { API_ID: this.apiId ?? process.env.API_ID, API_HASH: this.apiHash ?? process.env.API_HASH };
    const settings = join(this.folder, ".env");
    const there = existsSync(settings) ? readFileSync(settings, "utf8") : "";
    const missing = Object.keys(given).filter((name) => !given[name] && !new RegExp(`^\\s*${name}\\s*=\\s*\\S`, "m").test(there));
    if (missing.length) {
      console.log(`Get your own api_id and api_hash at ${WHERE} under "API development tools"`);
      const typed = { API_ID: () => terminal.ask("api_id: ", /^\d+$/), API_HASH: () => terminal.ask("api_hash: ", /^[0-9a-f]{32}$/i) };
      let lines = there && !there.endsWith("\n") ? "\n" : "";
      for (const name of missing) lines += `${name}=${await typed[name]()}\n`;
      appendFileSync(settings, lines, { mode: 0o600 });
      chmodSync(settings, 0o600);
    }
    return Object.fromEntries(Object.entries(given).filter(([, value]) => value).map(([name, value]) => [name, String(value)]));
  }

  async #enter(engine, terminal) {
    const { accounts } = await engine.ask("admin/getAccounts");
    this.#account = accounts[0]?.id;
    if (accounts.length) {
      try {
        this.me = wrap(await engine.ask("getMe", {}, this.#account), "User", this);
        return;
      } catch (problem) {
        this.me = wrap(accounts[0], "User", this);
        if (problem.code !== 401) return;
        console.log(problem.message);
        this.#account = undefined;
      }
    }
    this.me = wrap(await this.#logIn(engine, terminal), "User", this);
    this.#account = this.me.id;
    console.log("Logged in as", this.me.fullName);
  }

  async #logIn(engine, terminal) {
    const showWay = (state) => state.state === "code" && console.log(`Telegram has sent you a code ${WAYS[state.sent_by] ?? ""}`.trimEnd());
    let state;
    while (!state) {
      try {
        const phone = this.sessionString ? undefined : (this.phoneNumber ?? (await terminal.ask("Phone number with country code, for example +15551234567: ", /^[+\d ()-]+$/)));
        state = await engine.ask("login", this.sessionString ? { session: this.sessionString } : { phone_number: phone });
        showWay(state);
      } catch (problem) {
        if (problem.message.includes("API_ID")) {
          throw new ApiError(`apiId and apiHash do not belong together, look at ${WHERE}. If you typed them here, delete ${join(this.folder, ".env")} and start again`);
        }
        if (this.sessionString || this.phoneNumber || !problem.message.includes("phone number is wrong")) throw problem;
        console.log(problem.message);
      }
    }
    let tried = false;
    while (state.state !== "ready") {
      const step = state.state;
      let answer;
      if (step === "code") answer = (await terminal.ask("Code: ", /^[\d -]+$/)).replace(/[ -]/g, "");
      else if (this.password && !tried) [answer, tried] = [this.password, true];
      else answer = await terminal.ask(`Two-step password${state.hint ? ` (hint: ${state.hint})` : ""}: `, /^.+$/, true);
      try {
        state = await engine.ask("login", { login: state.login, [step]: answer });
        if (step === "code") showWay(state);
      } catch (problem) {
        if (problem.message.includes("expired")) throw problem;
        console.log(problem.message);
      }
    }
    return state.user;
  }

  async stop() {
    const engine = this.#engine;
    this.#engine = this.#starting = undefined;
    this.#heard = "";
    await engine?.stop();
    this.#end();
  }

  async run(main) {
    const stop = () => this.stop();
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    try {
      await this.start();
      if (main) return await main(this);
      await this.#ended;
    } finally {
      process.off("SIGINT", stop);
      process.off("SIGTERM", stop);
      await this.stop();
    }
  }
}

addMethods(Client);

export { ApiError, filters };
