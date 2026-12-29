// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Client, filters } from "telegram-userbot-api";
import { Engine, programPath } from "./node_modules/telegram-userbot-api/engine.js";

const folder = mkdtempSync(join(tmpdir(), "check_"));
const keys = { API_ID: "1", API_HASH: "0".repeat(32) };
const quiet = () => {};
const engine = new Engine(folder, keys, 0, { onUpdate: quiet, onProblem: quiet, onRestart: quiet });
assert.deepEqual((await engine.ask("admin/getAccounts")).accounts, []);

const second = new Engine(folder, keys, 0, { onUpdate: quiet, onProblem: quiet, onRestart: quiet });
await assert.rejects(second.ask("admin/getAccounts"), (problem) => console.log("Second program:", problem.message) ?? true);
await second.stop();
await assert.rejects(engine.ask("login", { qr: true }), (problem) => console.log("Telegram:", problem.message) ?? problem.message.includes("API_ID"));

const began = Date.now();
await engine.stop();
assert.equal(engine.child.exitCode, 0);
assert(Date.now() - began < 10_000);
rmSync(folder, { recursive: true });
assert(spawnSync(programPath(), ["settings"], { encoding: "utf8" }).stdout.includes("API_ID="));
const app = new Client("nobody", { workdir: folder });
app.onMessage(filters.me, filters.command("ping"), (message) => message.reply("pong"));
const quick = app.onAlbum(filters.chat("me"), filters.not(filters.regex(/^no/))).forward(["me", 5]).react("\u{1f44d}");
app.removeHandler(quick);
assert(!existsSync(folder));
console.log("Good:", process.platform, process.arch, "Node.js", process.version);
