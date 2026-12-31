// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream, readFileSync, readdirSync, utimesSync, writeFileSync } from "node:fs";
import { Readable } from "node:stream";
import { setTimeout as pause } from "node:timers/promises";

const [, , lib, sessionString] = process.argv;
const { Client, filters } = await import(lib);
const app = new Client("transfer", { sessionString });
const note = (name, value = null) => console.log(`NOTE ${JSON.stringify([name, value])}`);
const sha = (data) => createHash("sha256").update(data).digest("hex");
const failed = (work) => work().then(() => "nothing", (problem) => [problem.name, problem.message]);

async function joined(pieces, most = 0) {
  const out = [];
  for await (const piece of pieces) {
    out.push(piece);
    if (out.length === most) break;
  }
  return out;
}

function* cut(data, size = 70_001) {
  for (let at = 0; at < data.length; at += size) {
    yield data.subarray(at, at + size);
    yield Buffer.alloc(0);
  }
}

async function* later(data) {
  for (const piece of cut(data)) {
    await null;
    yield piece;
  }
}

function* broken(data) {
  yield* cut(data);
  throw new RangeError("the source has ended too early");
}

async function* endless(data) {
  yield* cut(data);
  await new Promise(() => {});
}

async function tests(message) {
  const steps = [];
  const path = await message.download({ progress: (done, total) => steps.push([done, total]) });
  const data = readFileSync(path);
  note("downloaded", [sha(data), steps]);

  const whole = await joined(message.stream());
  note("stream", [sha(Buffer.concat(whole)), Math.max(...whole.map((one) => one.length)), whole.length]);
  const middle = Buffer.concat(await joined(app.stream(message.document.file_id, { offset: 1_500_000, limit: 3_000_000 })));
  const end = Buffer.concat(await joined(message.stream({ offset: data.length - 5, limit: 100 })));
  note("middle", [middle.equals(data.subarray(1_500_000, 4_500_000)), (await joined(message.stream(), 2)).length, end.equals(data.subarray(-5)), await joined(message.stream({ offset: data.length, limit: 100 }))]);

  const [size, mib] = [data.length, 1 << 20];
  const ends = [
    [-5, 0, data.subarray(-5)],
    [-5, 5, data.subarray(-5)],
    [-5, 3, data.subarray(-5, -2)],
    [-5, 99, data.subarray(-5)],
    [-2 * mib - 3, 0, data.subarray(-2 * mib - 3)],
    [-3 * mib, mib + 9, data.subarray(-3 * mib, -2 * mib + 9)],
    [-size - 7, 9, data.subarray(0, 9)],
    [-1, 0, data.subarray(-1)],
  ];
  const agree = [];
  for (const [offset, limit, wanted] of ends) agree.push(Buffer.concat(await joined(message.stream({ offset, limit }))).equals(wanted));
  note("from the end", agree);
  note("wrong limit", await failed(async () => message.stream({ limit: -1 })));

  const sent = async (name, document, more) => {
    const steps = [];
    const progress = async (done, total) => {
      if (name === "path") await pause(50);
      steps.push([done, total]);
    };
    const answer = await app.sendDocument("me", document, { progress, ...more });
    note(name, [answer.document.file_name, answer.document.file_size, steps]);
  };
  await sent("path", path, { thumbnail: Buffer.from("\xff\xd8 small", "latin1") });
  await sent("generator", cut(data), { file_name: "made.bin" });
  await sent("half", { data: new Blob([data]), name: "half.bin" });
  await sent("later", later(data));
  const cat = spawn("cat", [path], { stdio: ["ignore", "pipe", "inherit"] });
  await sent("process", cat.stdout, { file_name: "cat.bin" });
  await sent("passed on", { data: message.stream(), name: "passed.bin" });
  await sent("small", new File([data.subarray(0, 10 << 20)], "small.bin"));
  const photo = await app.sendPhoto("me", cut(Buffer.concat([Buffer.from([255, 216]), data.subarray(0, 9000)]), 1000), { caption: "streamed" });
  note("photo", [photo.caption, photo.photo.length > 0]);
  const all = [];
  const album = await app.sendMediaGroup("me", [{ type: "document", media: createReadStream(path) }, { type: "document", media: path }], { progress: (...now) => all.push(now) });
  note("album", [album.map((one) => one.document.file_size), all, album[0].document.file_name]);

  note("broken", await failed(() => app.sendDocument("me", broken(data))));
  note("empty", await failed(() => app.sendDocument("me", [].values())));
  note("words", await failed(() => app.sendDocument("me", [5].values())));
  const copy = `${path}.copy`;
  writeFileSync(copy, data.subarray(0, -1));
  await pause(200);
  const enough = (done) => {
    if (done > 2 << 20) throw new RangeError("enough");
  };
  note("stopped", await failed(() => app.sendDocument("me", copy, { progress: enough })));
  note("stopped stream", await failed(() => app.sendDocument("me", cut(data), { progress: enough })));
  note("stopped download", await failed(() => message.download("other.bin", { progress: enough })));

  const slow = [];
  const progress = async (...now) => {
    await pause(400);
    slow.push(now);
  };
  await message.download("slow.bin", { progress });
  note("slow", slow);

  const aborted = (work) => {
    const control = new AbortController();
    return failed(() => work({ signal: control.signal, progress: (done) => done > 1 << 20 && control.abort() }));
  };
  utimesSync(copy, new Date(), new Date());
  await pause(200);
  note("cancelled", await aborted((more) => app.sendDocument("me", copy, more)));
  note("cancelled stream", await aborted((more) => app.sendDocument("me", endless(data), more)));
  note("cancelled download", await aborted((more) => app.download(message, "gone.bin", more)));
  note("cancelled before", await failed(() => app.sendDocument("me", Buffer.from("x"), { signal: AbortSignal.abort() })));
  const source = Readable.from(cut(data));
  await aborted((more) => app.sendDocument("me", source, more));
  await pause(300);
  note("closed", source.destroyed);
  note("parts", readdirSync(".").filter((name) => name.endsWith(".part")));
  note("folders", readdirSync(process.env.TMPDIR).filter((name) => name.startsWith("telegram_userbot_api_")));
  note("threads", []);
}

const got = new Promise((done) => app.onMessage(filters.document, done));
await app.run(async () => {
  note("up");
  await tests(await got);
  note("end");
});
