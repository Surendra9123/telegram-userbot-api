// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { spawn } from "node:child_process";
import { randomInt } from "node:crypto";
import { mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { debuglog } from "node:util";
import { FIRST_REST, LAST_UPDATES, LAST_WORDS, LONGEST_REST, UPLOADS_AT_ONCE, USUAL_NAMES } from "./constants.js";
import { files, lists } from "./tables.js";
import { Meter, Stream } from "./transfer.js";

const FILES = new Set([...files, "media", "file"]);
export const log = debuglog("telegram-userbot-api");

export class ApiError extends Error {
  constructor(description, code = 0, retryAfter = undefined) {
    super(description);
    this.name = "ApiError";
    this.description = description;
    this.code = code;
    this.retryAfter = retryAfter;
    this.proxyRefused = false;
  }
}

export class OutcomeUnknown extends ApiError {
  constructor(description, code = 0) {
    super(description, code);
    this.name = "OutcomeUnknown";
  }
}

const problemOf = ({ description, error_code: code, parameters }) => {
  const problem = parameters?.outcome_unknown ? new OutcomeUnknown(description, code) : new ApiError(description, code, parameters?.retry_after);
  problem.proxyRefused = Boolean(parameters?.proxy_refused);
  return problem;
};

export function programPath() {
  const own = process.env.USERBOT_API_PROGRAM;
  if (own) return own;
  const place = `${process.platform}-${process.arch}`;
  try {
    const about = createRequire(import.meta.url).resolve(`telegram-userbot-api-${place}/package.json`);
    return join(dirname(about), "bin", process.platform === "win32" ? "userbot_api.exe" : "userbot_api");
  } catch {
    throw new ApiError(`There is no program for ${place}. Install the package again without --omit=optional. It works on Linux (not Alpine), macOS and Windows.`);
  }
}

function isFile(path) {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

export function prepare(given) {
  const [folders, streams] = [[], []];
  const copy = (data, name) => {
    const folder = mkdtempSync(join(tmpdir(), "telegram_userbot_api_"));
    folders.push(folder);
    writeFileSync(join(folder, name), data);
    return `file://${join(folder, name)}`;
  };
  const value = (name, one) => {
    if (one instanceof Uint8Array) return copy(one, USUAL_NAMES[name] ?? "file");
    if (one instanceof URL) return one.protocol === "file:" ? `file://${fileURLToPath(one)}` : one.href;
    if (one instanceof Set) return [...one].map((x) => value("", x));
    if (Array.isArray(one)) return one.map((x) => value("", x));
    if (typeof one === "bigint") return String(one);
    const stream = FILES.has(name) && Stream.of(one, USUAL_NAMES[name] ?? "file");
    if (stream) return streams[streams.push(stream) - 1];
    if (one && typeof one === "object") {
      if (one.data instanceof Uint8Array && typeof one.name === "string") return copy(one.data, basename(one.name) || "file");
      return Object.fromEntries(Object.entries(one).map(([key, x]) => [key, value(key, x)]));
    }
    if (FILES.has(name) && typeof one === "string" && !one.includes("://") && isFile(one)) return `file://${resolve(one)}`;
    return one;
  };
  const ready = {};
  for (const [name, one] of Object.entries(given)) ready[name] = value(name, lists.has(name) && !Array.isArray(one) && !(one instanceof Set) && one != null ? [one] : one);
  return { ready, streams, copy, hasContent: folders.length + streams.length > 0, clean: () => folders.forEach((folder) => rmSync(folder, { recursive: true, force: true })) };
}

export class Engine {
  constructor(folder, environment, patience, { onUpdate, onProblem, onRestart }) {
    Object.assign(this, { folder, environment, patience, onUpdate, onProblem, onRestart });
    this.answers = new Map();
    this.number = 0;
    this.ending = false;
    this.worked = false;
    this.rest = FIRST_REST;
    this.lastWords = "";
    this.lastUpdates = new Set();
    this.program = programPath();
    this.start();
  }

  start() {
    const child = spawn(this.program, ["pipe", this.folder], { env: { ...process.env, ...this.environment }, stdio: ["pipe", "pipe", "pipe"], windowsHide: true });
    const before = new Set(this.lastUpdates);
    this.child = child;
    log("The engine %s runs with process id %s; see %s for its own log.", this.program, child.pid, join(this.folder, "userbot_api.log"));
    child.stdin.on("error", () => {});
    child.on("error", (problem) => (this.lastWords = problem.message));
    createInterface({ input: child.stderr }).on("line", (line) => {
      this.lastWords = line.trim() || this.lastWords;
      log("The engine says: %s", line);
    });
    createInterface({ input: child.stdout }).on("line", (line) => this.read(JSON.parse(line), line, before));
    this.closed = new Promise((done) => {
      child.on("close", (code, signal) => {
        log("The engine has ended with %s.", signal ?? code);
        done();
        this.gone();
      });
    });
  }

  read(line, raw, before) {
    this.worked = true;
    this.rest = FIRST_REST;
    const asked = this.answers.get(line.id);
    if (line.update) {
      const same = raw.slice(raw.indexOf('"update":'));
      if (before.has(same)) return;
      this.lastUpdates.add(same);
      if (this.lastUpdates.size > LAST_UPDATES) this.lastUpdates.delete(this.lastUpdates.values().next().value);
      if (log.enabled) log("Update %s for account %s: %s, for handlers %s.", line.update.update_id, line.account, Object.keys(line.update).filter((name) => name !== "update_id"), line.for);
      this.onUpdate(line.update, line.for ?? []);
    } else if (!asked) this.onProblem(problemOf(line));
    else if (line.progress) asked.meter.tell(line.progress);
    else {
      this.answers.delete(line.id);
      const wait = line.parameters?.retry_after;
      if (line.ok) asked.done(line.result);
      else if (wait && wait <= this.patience) setTimeout(() => this.send(asked), wait * 1000);
      else asked.fail(problemOf(line));
    }
  }

  gone() {
    const lost = [...this.answers.values()];
    this.answers.clear();
    const why = (this.lastWords || "The program has ended.").replace(/\.+$/, "");
    for (const asked of lost) asked.fail(this.worked ? new OutcomeUnknown(`${why}; it is unknown whether this request was carried out.`) : new ApiError(`${why}.`));
    if (this.ending || !this.worked) return;
    console.error(`Telegram Userbot API: ${why}. Starting it again.`);
    setTimeout(() => {
      if (this.ending) return;
      this.start();
      this.onRestart();
    }, this.rest);
    this.rest = Math.min(this.rest * 2, LONGEST_REST);
  }

  send(asked) {
    if (this.ending || this.child.exitCode !== null || this.child.signalCode !== null) {
      asked.fail(new ApiError(this.lastWords || "The program has ended."));
      return;
    }
    if (asked.unwanted) {
      asked.fail(new ApiError("The request was cancelled."));
      return;
    }
    asked.id = ++this.number;
    this.answers.set(asked.id, asked);
    this.child.stdin.write(`${JSON.stringify({ id: asked.id, ...asked.request })}\n`);
  }

  async ask(method, params = {}, account = undefined) {
    const { progress, signal } = params;
    if (signal instanceof AbortSignal) signal.throwIfAborted();
    const { ready, clean, streams, copy } = prepare(params);
    const began = performance.now();
    let said = "done";
    const asked = { request: { method, params: ready, account }, unwanted: false };
    const stop = () => {
      asked.unwanted = true;
      streams.forEach((stream) => stream.stop());
      if (this.answers.get(asked.id) === asked) this.ask("cancelTransfer", { id: asked.id }, account).catch(() => {});
    };
    if (typeof progress === "function") {
      delete ready.progress;
      asked.request.progress = true;
      asked.meter = new Meter(progress, stop);
    }
    if (signal instanceof AbortSignal) {
      delete ready.signal;
      signal.addEventListener("abort", stop, { once: true });
    }
    try {
      for (const stream of streams) stream.address = await this.upload(asked, stream, copy);
      const result = await new Promise((done, fail) => this.send(Object.assign(asked, { done, fail })));
      await asked.meter?.work;
      if (asked.meter?.problem) console.error("Telegram Userbot API: The progress function has failed after the transfer:", asked.meter.problem);
      return result;
    } catch (problem) {
      await asked.meter?.work;
      said = problem.message;
      throw asked.unwanted ? (asked.meter?.problem ?? signal?.reason ?? problem) : problem;
    } finally {
      if (signal instanceof AbortSignal) signal.removeEventListener("abort", stop);
      if (log.enabled) log("%s(%s) took %d ms: %s", method, Object.keys(ready).join(", "), Math.round(performance.now() - began), said);
      clean();
    }
  }

  async upload(asked, stream, copy) {
    const about = { upload_id: randomInt(1, 2 ** 47), name: stream.name };
    const flying = [];
    let [number, done] = [0, 0];
    const send = (data, more) => this.ask("uploadPart", { ...about, part: number++, data: data.toString("base64"), ...more }, asked.request.account);
    const confirmed = async () => {
      done += (await flying.shift()).size;
      asked.meter?.tell({ done, total: 0 });
    };
    for await (const [data, isLast] of stream.heldBack()) {
      if (asked.unwanted) throw new ApiError("The upload was cancelled.");
      if (isLast && !number) return copy(data, stream.name);
      while (flying.length >= (isLast ? 1 : UPLOADS_AT_ONCE)) await confirmed();
      if (isLast) {
        const total = done + data.length;
        const { file } = await send(data, { file_size: total });
        asked.meter?.tell({ done: total, total });
        if (asked.meter) asked.meter.before += total;
        return file;
      }
      const part = send(data);
      part.catch(() => {});
      flying.push(part);
    }
  }

  async stop() {
    this.ending = true;
    this.child.stdin.end();
    const killer = setTimeout(() => this.child.kill("SIGKILL"), LAST_WORDS);
    await this.closed;
    clearTimeout(killer);
  }
}

