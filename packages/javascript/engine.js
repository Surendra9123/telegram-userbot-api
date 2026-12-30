// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { debuglog } from "node:util";
import { files, lists } from "./tables.js";

const FILES = new Set([...files, "media"]);
const USUAL_NAMES = { photo: "photo.jpg", video: "video.mp4", audio: "audio.mp3", voice: "voice.ogg", animation: "animation.mp4", video_note: "video.mp4", sticker: "sticker.webp", thumbnail: "photo.jpg", cover: "photo.jpg" };
const LAST_WORDS = 20_000;
const LAST_UPDATES = 500;
export const log = debuglog("telegram-userbot-api");

export class ApiError extends Error {
  constructor(description, code = 0, retryAfter = undefined) {
    super(description);
    this.name = "ApiError";
    this.description = description;
    this.code = code;
    this.retryAfter = retryAfter;
  }
}

export class OutcomeUnknown extends ApiError {
  constructor(description, code = 0) {
    super(description, code);
    this.name = "OutcomeUnknown";
  }
}

const problemOf = ({ description, error_code: code, parameters }) => (parameters?.outcome_unknown ? new OutcomeUnknown(description, code) : new ApiError(description, code, parameters?.retry_after));

export function programPath() {
  const own = process.env.USERBOT_API_PROGRAM;
  if (own) return own;
  const place = `${process.platform}-${process.arch}`;
  try {
    const about = createRequire(import.meta.url).resolve(`telegram-userbot-api-${place}/package.json`);
    return join(dirname(about), "bin", process.platform === "win32" ? "userbot_api.exe" : "userbot_api");
  } catch {
    throw new ApiError(`there is no program for ${place}. Install the package again without --omit=optional. It works on Linux (not Alpine), macOS and Windows`);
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
  const folders = [];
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
    if (one && typeof one === "object") {
      if (one.data instanceof Uint8Array && typeof one.name === "string") return copy(one.data, basename(one.name) || "file");
      return Object.fromEntries(Object.entries(one).map(([key, x]) => [key, value(key, x)]));
    }
    if (FILES.has(name) && typeof one === "string" && !one.includes("://") && isFile(one)) return `file://${resolve(one)}`;
    return one;
  };
  const ready = {};
  for (const [name, one] of Object.entries(given)) ready[name] = value(name, lists.has(name) && !Array.isArray(one) && !(one instanceof Set) && one != null ? [one] : one);
  return { ready, clean: () => folders.forEach((folder) => rmSync(folder, { recursive: true, force: true })), copied: folders.length > 0 };
}

export class Engine {
  constructor(folder, environment, patience, { onUpdate, onProblem, onRestart }) {
    Object.assign(this, { folder, environment, patience, onUpdate, onProblem, onRestart });
    this.answers = new Map();
    this.number = 0;
    this.ending = false;
    this.worked = false;
    this.rest = 1000;
    this.lastWords = "";
    this.lastUpdates = new Set();
    this.program = programPath();
    this.start();
  }

  start() {
    const child = spawn(this.program, ["pipe", this.folder], { env: { ...process.env, ...this.environment }, stdio: ["pipe", "pipe", "pipe"], windowsHide: true });
    const before = new Set(this.lastUpdates);
    this.child = child;
    log("the engine %s runs with process id %s, its own log is %s", this.program, child.pid, join(this.folder, "userbot_api.log"));
    child.stdin.on("error", () => {});
    child.on("error", (problem) => (this.lastWords = problem.message));
    createInterface({ input: child.stderr }).on("line", (line) => {
      this.lastWords = line.trim() || this.lastWords;
      log("the engine says: %s", line);
    });
    createInterface({ input: child.stdout }).on("line", (line) => this.read(JSON.parse(line), line, before));
    this.closed = new Promise((done) => {
      child.on("close", (code, signal) => {
        log("the engine has ended with %s", signal ?? code);
        done();
        this.gone();
      });
    });
  }

  read(line, raw, before) {
    this.worked = true;
    this.rest = 1000;
    const asked = this.answers.get(line.id);
    if (line.update) {
      const same = raw.slice(raw.indexOf('"update":'));
      if (before.has(same)) return;
      this.lastUpdates.add(same);
      if (this.lastUpdates.size > LAST_UPDATES) this.lastUpdates.delete(this.lastUpdates.values().next().value);
      if (log.enabled) log("update %s for account %s: %s, for handlers %s", line.update.update_id, line.account, Object.keys(line.update).filter((name) => name !== "update_id"), line.for);
      this.onUpdate(line.update, line.for ?? []);
    } else if (!asked) this.onProblem(problemOf(line));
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
    const why = this.lastWords || "the program has ended";
    for (const asked of lost) asked.fail(this.worked ? new OutcomeUnknown(`${why}, it is unknown whether this request was carried out`) : new ApiError(why));
    if (this.ending || !this.worked) return;
    console.error(`Telegram Userbot API: ${why}, starting it again`);
    setTimeout(() => {
      if (this.ending) return;
      this.start();
      this.onRestart();
    }, this.rest);
    this.rest = Math.min(this.rest * 2, 30_000);
  }

  send(asked) {
    if (this.ending || this.child.exitCode !== null || this.child.signalCode !== null) {
      asked.fail(new ApiError(this.lastWords || "the program has ended"));
      return;
    }
    const id = ++this.number;
    this.answers.set(id, asked);
    this.child.stdin.write(`${JSON.stringify({ id, ...asked.request })}\n`);
  }

  async ask(method, params = {}, account = undefined) {
    const { ready, clean, copied } = prepare(params);
    const began = performance.now();
    let said = "done";
    try {
      return await new Promise((done, fail) => this.send({ request: { method, params: ready, account }, done, fail }));
    } catch (problem) {
      said = problem.message;
      throw problem;
    } finally {
      if (log.enabled) log("%s(%s): %s after %d ms", method, Object.keys(ready).join(", "), said, Math.round(performance.now() - began));
      if (copied) clean();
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

