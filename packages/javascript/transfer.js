// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { basename } from "node:path";
import { PIECE, PIECES_AT_ONCE, SMALL_PARTS, UPLOAD_PART } from "./constants.js";

export class Meter {
  before = 0;

  constructor(progress, stop) {
    Object.assign(this, { progress, stop });
  }

  tell({ done, total }) {
    this.latest = [this.before + done, total && this.before + total];
    if (!this.busy && !this.problem) this.work = this.run();
  }

  async run() {
    this.busy = true;
    while (this.latest && !this.problem) {
      const latest = this.latest;
      this.latest = undefined;
      try {
        await this.progress(...latest);
      } catch (problem) {
        this.problem = problem ?? new Error("The progress function has failed.");
        this.stop();
      }
    }
    this.busy = false;
  }
}

const isSource = (one) => one !== null && typeof one === "object" && (Symbol.asyncIterator in one || typeof one.next === "function");

export class Stream {
  address = "";
  unwanted = false;

  constructor(source, name) {
    Object.assign(this, { source, name });
  }

  static of(one, usual) {
    if (one instanceof Blob) return new Stream(one.stream(), basename(one.name ?? "") || usual);
    if (isSource(one)) return new Stream(one, typeof one.path === "string" ? basename(one.path) : usual);
    const inside = one !== null && typeof one === "object" && typeof one.name === "string" && Stream.of(one.data, usual);
    return inside ? new Stream(inside.source, basename(one.name) || usual) : undefined;
  }

  toJSON() {
    return this.address;
  }

  stop() {
    this.unwanted = true;
    this.wake?.({ done: true });
  }

  async *chunks() {
    const steps = this.source[Symbol.asyncIterator]?.() ?? this.source;
    try {
      while (!this.unwanted) {
        const { value, done } = await new Promise((resolve, reject) => {
          this.wake = resolve;
          Promise.resolve(steps.next()).then(resolve, reject);
        });
        if (done) return;
        const chunk = typeof value === "string" ? Buffer.from(value) : value;
        if (!(chunk instanceof Uint8Array)) throw new TypeError(`A file must give its content as bytes, not as ${value === null ? "null" : typeof value}.`);
        yield chunk;
      }
    } finally {
      Promise.resolve(steps.return?.()).catch(() => {});
    }
  }

  async *parts() {
    let [pieces, size] = [[], 0];
    for await (let chunk of this.chunks()) {
      while (size + chunk.length >= UPLOAD_PART) {
        const taken = UPLOAD_PART - size;
        yield Buffer.concat([...pieces, chunk.subarray(0, taken)]);
        [chunk, pieces, size] = [chunk.subarray(taken), [], 0];
      }
      if (chunk.length) pieces.push(chunk);
      size += chunk.length;
    }
    if (size) yield Buffer.concat(pieces);
  }

  async *heldBack() {
    const held = [];
    let isBig = false;
    for await (const part of this.parts()) {
      held.push(part);
      isBig ||= held.length > SMALL_PARTS;
      while (isBig && held.length > 1) yield [held.shift(), false];
    }
    yield [Buffer.concat(held), true];
  }
}

export async function* pieces(ask, offset, limit) {
  let [at, end, isSure] = [offset, limit ? offset + limit : Infinity, false];
  const flying = [];
  for (;;) {
    while (flying.length < (isSure ? PIECES_AT_ONCE : 1) && at < end) {
      const size = Math.min(PIECE - (Math.max(at, 0) % PIECE), end - at);
      const answer = ask(at, size);
      answer.catch(() => {});
      flying.push([size, answer]);
      at += size;
    }
    if (!flying.length) return;
    const [size, answer] = flying.shift();
    const { data, file_size: whole } = await answer;
    const piece = Buffer.from(data, "base64");
    if (whole && !isSure) {
      const start = Math.max(whole + offset, 0);
      if (offset < 0) [at, end] = [start + piece.length, limit ? start + limit : Infinity];
      [end, isSure] = [Math.min(end, whole), true];
    } else if (piece.length < size) end = at;
    if (piece.length) yield piece;
  }
}
