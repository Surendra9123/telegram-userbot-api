// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { existsSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { ANSWER_ONLY, FIRST_NUMBER } from "./constants.js";
import { ApiError, log, prepare } from "./engine.js";
import { every } from "./filters.js";
import { ContinuePropagation, StopPropagation, camel, params, withStyle, wrap } from "./objects.js";
import { methods, shortcuts, updates } from "./tables.js";

const SHAPES = Object.fromEntries(Object.values(updates).flatMap(([kinds, shape]) => kinds.map((kind) => [kind, shape])));

const isError = (one) => one === Error || one?.prototype instanceof Error;
const whole = (filters) => (filters.length ? every(...filters) : undefined);

export class TimeoutError extends Error {
  name = "TimeoutError";
}

function parted(given) {
  const place = typeof given.at(-1) === "function" || !given.length ? {} : given.pop();
  const call = typeof given.at(-1) === "function" && !given.at(-1).rule ? given.pop() : undefined;
  if (given.some((one) => typeof one !== "function")) throw new TypeError("Give filters, then the function, then { group } if you need it.");
  return { place, call, filters: given };
}

function parts(filter) {
  return filter ? [filter, ...(filter.parts ?? []).flatMap(parts)] : [];
}

export class Actions {
  #add;

  constructor(add) {
    this.#add = add;
  }

  call(method, given = {}) {
    const { clean, hasContent } = prepare(given);
    if (hasContent) {
      clean();
      throw new ApiError("An action needs the path, link or file_id of a file, not its content.");
    }
    const to = given.chat_id;
    this.#add((Array.isArray(to) || to instanceof Set ? [...to] : [to]).map((chat_id) => ({ method, params: { ...given, chat_id } })));
    return this;
  }
}

const acting = Object.fromEntries(
  Object.entries(shortcuts).map(([owner, all]) => {
    const kind = class extends Actions {};
    for (const [name, [method, bound]] of Object.entries(all)) {
      if (ANSWER_ONLY.test(method)) continue;
      const places = Object.fromEntries(Object.entries(bound).map(([one, path]) => [one, `{${path}}`]));
      kind.prototype[name] = function (...given) {
        return this.call(method, params(method, given, places));
      };
    }
    return [owner, kind];
  }),
);

export class Desk {
  #client;
  #ask;
  #placed = new Map();
  #number = 0;
  #expected = new Set();
  #lines = new Map();
  inOrder = false;

  constructor(client, ask) {
    this.#client = client;
    this.#ask = ask;
  }

  add(handler) {
    this.#placed.set(++this.#number, handler);
    for (const part of parts(handler.filter)) part.watching?.add(this.changed);
    this.changed();
  }

  remove(gone) {
    for (const [number, { call, actions }] of this.#placed) if (gone === call || (gone && gone === actions)) this.#placed.delete(number);
    this.changed();
  }

  changed = () => {};

  on(kinds, shape, given) {
    const { place, call, filters } = parted(given);
    const about = { kinds, filter: whole(filters), group: place.group ?? 0 };
    if (call) {
      this.add({ ...about, call });
      return this.#client;
    }
    const steps = [];
    const actions = new (acting[shape] ?? Actions)((more) => {
      steps.push(...more);
      if (steps.length === more.length) this.add({ ...about, actions, steps });
      else this.changed();
    });
    return actions;
  }

  life(name, given, kind) {
    const place = typeof given.at(-1) === "function" ? {} : given.pop();
    const call = given.pop();
    if (typeof call !== "function") throw new TypeError("Give the function that is called.");
    const errors = given.filter(isError);
    const filters = given.filter((one) => !isError(one));
    this.add({ life: name, kinds: kind ? ["connection"] : [], filter: kind ?? whole(filters), group: place?.group ?? 0, call, errors });
    return this.#client;
  }

  wishes(style) {
    const ready = ({ method, params }) => ({ method, params: prepare(withStyle(method, params, style)).ready });
    const heard = [...this.#placed].filter(([, { kinds }]) => kinds.length);
    return heard.map(([id, { kinds, filter, group, steps = [] }]) => ({ id, group, kinds, filter: filter?.rule, actions: steps.map(ready) }));
  }

  take(update, numbers) {
    const kind = Object.keys(update).find((name) => name !== "update_id");
    const what = wrap(update[kind], SHAPES[kind] ?? "Object", this.#client);
    const chat = this.inOrder && (update[kind].chat ?? update[kind].message?.chat)?.id;
    if (!chat) return this.#handOut(update, kind, what, numbers);
    const isAsked = (number) => this.#placed.get(Math.abs(number))?.group === FIRST_NUMBER;
    const asked = numbers.filter(isAsked);
    const taken = asked.length && this.#handOut(update, kind, what, asked);
    const usual = numbers.filter((number) => !isAsked(number));
    const lines = this.#lines;
    const isOver = () => lines !== this.#lines && !log("A message was still waiting for its turn and is not handled.");
    const line = Promise.all([taken, lines.get(chat)]).then(([isTaken]) => isTaken || isOver() || this.#handOut(update, kind, what, usual)).then(() => lines.get(chat) === line && lines.delete(chat));
    lines.set(chat, line);
    return line;
  }

  async #handOut(update, kind, what, numbers) {
    let done;
    for (const number of numbers) {
      const handler = this.#placed.get(Math.abs(number));
      if (!handler || done === handler.group) continue;
      try {
        if (number < 0 && !(await handler.filter(what))) {
          log("The filters of handler %d do not fit.", -number);
          continue;
        }
      } catch (problem) {
        await this.failed(problem, what);
        continue;
      }
      try {
        log("Handler %d is called for %s.", Math.abs(number), kind);
        if (handler.steps) this.#ask("runHandler", { handler: Math.abs(number), update: update[kind] }).catch(() => {});
        else if (handler.life) await handler.call(this.#client);
        else await handler.call(what, this.#client);
      } catch (problem) {
        if (problem instanceof ContinuePropagation) continue;
        if (problem instanceof StopPropagation) return true;
        await this.failed(problem, what);
      }
      if (!handler.life) done = handler.group;
    }
    return false;
  }

  async failed(problem, what) {
    const wanted = ({ life, errors }) => life === "error" && (!errors.length || errors.some((one) => problem instanceof one));
    for (const { filter, call } of [...this.#placed.values()].filter(wanted).sort((a, b) => a.group - b.group)) {
      try {
        if (filter && !(what && (await filter(what)))) continue;
        await call(problem, what, this.#client);
        return;
      } catch (other) {
        if (other instanceof ContinuePropagation) continue;
        if (other instanceof StopPropagation) return;
        console.error("An error handler has failed:", other);
      }
    }
    console.error("A handler has failed:", problem);
  }

  problem(problem) {
    if ([...this.#placed.values()].some(({ life }) => life === "error")) this.failed(problem);
    else console.error("Telegram Userbot API:", problem.message);
  }

  async live(name) {
    for (const { life, call } of [...this.#placed.values()]) {
      if (life !== name) continue;
      try {
        await call(this.#client);
      } catch (problem) {
        await this.failed(problem);
      }
    }
  }

  expect(filters, kind, timeout, question) {
    const [kinds] = updates[camel(`on_${kind}`)] ?? [[kind]];
    let end;
    const answer = new Promise((done, fail) => {
      let late;
      let over;
      const ended = new Promise((done) => (over = done));
      const call = async (what) => {
        const number = question ? await Promise.race([question, ended]) : -1;
        if (!this.#expected.has(end) || what.message_id <= number) throw new ContinuePropagation();
        end(undefined, what);
        throw new StopPropagation();
      };
      end = (problem, what) => {
        if (!this.#expected.delete(end)) return;
        clearTimeout(late);
        over();
        this.remove(call);
        if (problem) fail(problem);
        else done(what);
      };
      if (timeout !== undefined) late = setTimeout(() => end(new TimeoutError(`There was no answer within ${timeout} seconds.`)), timeout * 1000);
      this.#expected.add(end);
      this.add({ kinds, filter: whole(filters), group: FIRST_NUMBER, call });
    });
    return { answer, end };
  }

  close() {
    for (const end of [...this.#expected]) end(new ApiError("The client has stopped."));
    this.#lines = new Map();
  }
}

export async function plugins(given, client) {
  const { root, include, exclude = [] } = typeof given === "string" ? { root: given } : given;
  const folder = resolve(root);
  if (!existsSync(folder)) throw new ApiError(`There is no folder ${folder} with plugins.`);
  const paths = readdirSync(folder, { recursive: true }).filter((path) => /\.m?js$/.test(path) && !path.includes("node_modules"));
  for (const path of paths.sort()) {
    const inside = path.replace(/\.m?js$/, "").replaceAll(/[\\/]/g, ".");
    const listed = (names) => names.some((name) => inside === name || inside.startsWith(`${name}.`));
    if ((include && !listed(include)) || listed(exclude)) continue;
    const { default: add } = await import(pathToFileURL(join(folder, path)));
    if (typeof add === "function") await add(client);
  }
}
