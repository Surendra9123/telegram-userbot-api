#!/usr/bin/env node
// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { spawn } from "node:child_process";
import { programPath } from "./engine.js";

const child = spawn(programPath(), process.argv.slice(2), { stdio: "inherit" });
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => child.kill(signal));
child.on("error", (problem) => {
  console.error(problem.message);
  process.exit(1);
});
child.on("close", (code) => process.exit(code ?? 0));
