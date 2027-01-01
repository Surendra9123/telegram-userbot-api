// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, extname, isAbsolute, join, resolve } from "node:path";
import { CODE_WAYS, ENDINGS, KEYS_FROM, PROXY_METHODS, WITH_FILES } from "./constants.js";
import { ApiError, Engine, OutcomeUnknown, log } from "./engine.js";
import { Desk, TimeoutError, plugins } from "./events.js";
import * as filters from "./filters.js";
import { ContinuePropagation, StopPropagation, addMethods, wrap, withStyle } from "./objects.js";
import { updates } from "./tables.js";
import { Terminal } from "./terminal.js";
import { pieces } from "./transfer.js";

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
  throw new ApiError("There is no file in this message.");
}

function freePlace(path) {
  const end = extname(path);
  const start = join(dirname(path), basename(path, end));
  let found = path;
  for (let number = 1; existsSync(found); number++) found = `${start} (${number})${end}`;
  return found;
}

function placeOf(path, asGiven = false) {
  const whole = existsSync(path) ? path : path.replace(/^~(?=$|[\\/])/, homedir());
  return asGiven ? whole : resolve(whole);
}

const isFolder = (path) => existsSync(path) && statSync(path).isDirectory();

export class Client {
  #engine;
  #starting;
  #stopping;
  #account;
  #desk = new Desk(this, (method, params) => this.request(method, params));
  #heard = "[]";
  #plugged = false;
  #ended;
  #end = () => {};

  constructor(name = "my_account", { apiId, apiHash, botToken, phoneNumber, password, sessionString, proxy, transport, testMode = false, parseMode, skipUpdates = false, sleepThreshold = 60, inOrder = false, workdir = ".", downloadDir, plugins } = {}) {
    Object.assign(this, { name, apiId, apiHash, phoneNumber, transport, testMode, parseMode, skipUpdates, sleepThreshold, plugins });
    this.#desk.inOrder = inOrder;
    this.#desk.changed = () => this.#engine && this.#listen();
    for (const [secret, value] of Object.entries({ botToken, password, sessionString, proxy })) Object.defineProperty(this, secret, { value });
    this.folder = placeOf(isAbsolute(name) ? name : join(workdir, name));
    this.downloadDir = downloadDir && placeOf(downloadDir);
    this.me = undefined;
  }

  async request(method, params = {}, kind = "") {
    await this.#ready(method);
    return wrap(await this.#engine.ask(method, withStyle(method, params, this.parseMode), this.#account), kind, this);
  }

  call(method, params) {
    return this.request(method, params);
  }

  invoke(method, params) {
    return this.request(`raw/${method}`, params);
  }

  async *#pages(method, kind, name, step, limit, params, goOn) {
    for (let count = 0; ; ) {
      const page = await this.request(method, { ...params, limit: limit ? Math.min(limit - count, step) : step }, kind);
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

  async download(what, path, more) {
    if (path && typeof path === "object") return this.download(what, undefined, path);
    const [file_id, name] = fileIn(what);
    let target = path ? resolve(this.downloadDir ?? ".", placeOf(path, true)) : (this.downloadDir ?? "downloads");
    if (!path || /[\\/]$/.test(path) || isFolder(target)) target = freePlace(join(target, name));
    target = resolve(target);
    mkdirSync(dirname(target), { recursive: true });
    await this.request("downloadFile", { ...more, file_id, path: target });
    return target;
  }

  stream(what, { offset = 0, limit = 0 } = {}) {
    const [file_id] = fileIn(what);
    if (limit < 0) throw new RangeError("limit must not be negative.");
    return pieces((offset, limit) => this.request("downloadPart", { file_id, offset, limit }), offset, limit);
  }

  onUpdate(kinds, ...given) {
    return this.#desk.on([kinds].flat(), "Object", given);
  }

  static {
    for (const [name, [kinds, shape]] of Object.entries(updates)) {
      this.prototype[name] = function (...given) {
        return this.#desk.on(kinds, shape, given);
      };
    }
  }

  onStart(...given) {
    return this.#desk.life("start", given);
  }

  onStop(...given) {
    return this.#desk.life("stop", given);
  }

  onConnect(...given) {
    return this.#desk.life("connect", given, filters.field("is_connected", true));
  }

  onDisconnect(...given) {
    return this.#desk.life("disconnect", given, filters.field("is_connected", false));
  }

  onError(...given) {
    return this.#desk.life("error", given);
  }

  removeHandler(handler) {
    this.#desk.remove(handler);
    return this;
  }

  #listen(again = false) {
    const handlers = this.#desk.wishes(this.parseMode);
    const wanted = JSON.stringify(handlers);
    if (wanted === this.#heard && !(again && handlers.length)) return;
    this.#heard = wanted;
    this.#engine.ask("receiveUpdates", { handlers, patience: this.sleepThreshold }, this.#account).catch((problem) => {
      if (this.#engine) console.error("No updates:", problem.message);
    });
  }

  async listen(...given) {
    const { timeout, kind = "message" } = typeof given.at(-1) === "function" ? {} : (given.pop() ?? {});
    await this.start();
    return this.#desk.expect(given, kind, timeout).answer;
  }

  async ask(chat_id, text, ...given) {
    const { timeout, ...more } = typeof given.at(-1) === "function" ? {} : (given.pop() ?? {});
    await this.start();
    const here = filters.chat(chat_id);
    const mine = here.who.has("me") || here.who.has(this.me.id);
    let asked;
    const question = new Promise((done) => (asked = done));
    const { answer, end } = this.#desk.expect([here, ...(mine ? [] : [filters.incoming]), ...given], "message", timeout, question);
    this.request("sendMessage", { chat_id, text, ...more }, "Message").then((sent) => {
      if (!here.who.has(sent.chat.id)) here.add(sent.chat.id);
      asked(sent.message_id);
    }, end);
    return answer;
  }

  start() {
    return this.#ready();
  }

  #ready(first) {
    this.#starting ??= this.#start(first).catch((problem) => {
      this.#starting = undefined;
      throw problem;
    });
    return this.#starting;
  }

  async #start(first) {
    mkdirSync(this.folder, { recursive: true, mode: 0o700 });
    if (!existsSync(join(this.folder, ".gitignore"))) writeFileSync(join(this.folder, ".gitignore"), "*\n");
    const terminal = new Terminal();
    let engine;
    try {
      if (this.plugins && !this.#plugged) await plugins(this.plugins, this);
      this.#plugged = true;
      const keys = await this.#keys(terminal);
      engine = new Engine(this.folder, keys, this.sleepThreshold, {
        onUpdate: (update, numbers) => this.#engine === engine && this.#desk.take(update, numbers),
        onProblem: (problem) => this.#desk.problem(problem),
        onRestart: () => this.#listen(true),
      });
      await this.#enter(engine, terminal, first);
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
    this.#starting = Promise.resolve(this);
    await this.#desk.live("start");
    return this;
  }

  async #keys(terminal) {
    const given = { API_ID: this.apiId ?? process.env.API_ID, API_HASH: this.apiHash ?? process.env.API_HASH };
    const settings = join(this.folder, ".env");
    const there = existsSync(settings) ? readFileSync(settings, "utf8") : "";
    const missing = Object.keys(given).filter((name) => !this.sessionString && !given[name] && !new RegExp(`^\\s*${name}\\s*=\\s*\\S`, "m").test(there));
    if (missing.length) {
      console.log(`Get your own api_id and api_hash at ${KEYS_FROM} under "API development tools".`);
      const typed = { API_ID: () => terminal.ask("api_id: ", /^\d+$/), API_HASH: () => terminal.ask("api_hash: ", /^[0-9a-f]{32}$/i) };
      let lines = there && !there.endsWith("\n") ? "\n" : "";
      for (const name of missing) lines += `${name}=${await typed[name]()}\n`;
      appendFileSync(settings, lines, { mode: 0o600 });
      chmodSync(settings, 0o600);
    }
    return Object.fromEntries(Object.entries(given).filter(([, value]) => value).map(([name, value]) => [name, String(value)]));
  }

  async #enter(engine, terminal, first) {
    const { accounts } = await engine.ask("admin/getAccounts");
    this.#account = accounts[0]?.id;
    if (accounts.length && !this.sessionString) {
      if (this.proxy || this.transport) await engine.ask("setProxy", this.#way(), this.#account);
      try {
        this.me = wrap(await this.#found(engine, accounts[0], first), "User", this);
        return;
      } catch (problem) {
        if (problem.code !== 401) throw problem;
        console.log(problem.message);
        this.#account = undefined;
      }
    }
    const { login, user } = await this.#logIn(engine, terminal);
    this.me = wrap(user, "User", this);
    this.#account = this.me.id;
    log("Logged in as account %s.", this.#account);
    if (login) console.log(`Logged in as ${this.me.fullName}.`);
    else if (this.proxy || this.transport) {
      await engine.ask("setProxy", this.#way(), this.#account);
      this.me = wrap(await this.#found(engine, user, first), "User", this);
    }
  }

  async #found(engine, known, first) {
    try {
      return await engine.ask("getMe", {}, this.#account);
    } catch (problem) {
      if (problem.proxyRefused && PROXY_METHODS.includes(first)) return known;
      if (problem.proxyRefused && !this.proxy) console.error("This proxy was saved by an earlier start. deleteProxy() removes it, setProxy() saves another one.");
      if (problem.proxyRefused || problem.code === 401) throw problem;
      console.error("There is no connection to Telegram yet. The program goes on trying.", problem.message);
      return known;
    }
  }

  #way() {
    return { proxy: this.proxy, transport: this.transport };
  }

  async #logIn(engine, terminal) {
    const showWay = (state) => state.state === "code" && console.log(`${`Telegram has sent you a code ${CODE_WAYS[state.sent_by] ?? ""}`.trimEnd()}.`);
    let state;
    while (!state) {
      try {
        let who = this.sessionString ? { session: this.sessionString } : { bot_token: this.botToken };
        if (!this.sessionString && !this.botToken) {
          const given = this.phoneNumber ?? (await terminal.ask("Phone number with country code, for example +15551234567, or the token of a bot: ", /^([+\d ()-]+|\d+:[\w-]+)$/));
          who = { [given.includes(":") ? "bot_token" : "phone_number"]: given };
        }
        state = await engine.ask("login", { ...who, ...this.#way(), test_mode: this.testMode || undefined });
        showWay(state);
      } catch (problem) {
        if (problem.message.includes("API_ID")) {
          throw new ApiError(`apiId and apiHash do not belong together. Look at ${KEYS_FROM}. If you typed them here, delete ${join(this.folder, ".env")} and start again.`);
        }
        if (this.botToken || this.sessionString || this.phoneNumber || !/phone number is wrong|bot token/.test(problem.message)) throw problem;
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
    return state;
  }

  async stop() {
    if (this.#engine) this.#stopping ??= this.#stop();
    await this.#stopping;
  }

  async #stop() {
    await this.#desk.live("stop");
    const engine = this.#engine;
    this.#engine = this.#starting = undefined;
    this.#heard = "[]";
    this.#desk.close();
    await engine.stop();
    this.#stopping = undefined;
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

export { ApiError, ContinuePropagation, OutcomeUnknown, StopPropagation, TimeoutError, filters };
