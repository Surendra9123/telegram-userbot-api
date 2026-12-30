// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { createInterface } from "node:readline";
import { Writable } from "node:stream";
import { ApiError } from "./engine.js";

export class Terminal {
  #lines;
  #asker;
  #hidden = false;

  #open() {
    const output = new Writable({
      write: (data, _, done) => {
        if (!this.#hidden) process.stdout.write(data);
        done();
      },
    });
    this.#asker = createInterface({ input: process.stdin, output, terminal: process.stdin.isTTY === true });
    this.#asker.on("SIGINT", () => {
      process.stdout.write("\n");
      process.exit(130);
    });
    this.#lines = this.#asker[Symbol.asyncIterator]();
  }

  async ask(question, pattern, hidden = false) {
    if (!this.#asker) this.#open();
    for (;;) {
      process.stdout.write(question);
      this.#hidden = hidden;
      const { value, done } = await this.#lines.next();
      if (hidden && process.stdin.isTTY) process.stdout.write("\n");
      this.#hidden = false;
      if (done) throw new ApiError("The login needs answers. Run the program once in a terminal.");
      if (pattern.test(value.trim())) return value.trim();
    }
  }

  close() {
    this.#asker?.close();
  }
}
