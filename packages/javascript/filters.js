// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

const SPACE = /(?:[^\S\ufeff]|[\x1c-\x1f\x85])+/u;

const list = (given) => (typeof given === "string" || !given?.[Symbol.iterator] ? [given] : [...given]);
const words = (what) => what.text ?? what.caption ?? what.data ?? what.query ?? what.invoice_payload ?? "";
const at = (what, path) => path.reduce((found, name) => (name === "from" ? (found?.from ?? found?.user) : found?.[name]), path[0] === "chat" && !what.chat ? what.message : what);
const waits = (found) => typeof found?.then === "function";
const same = (one, other) => one === other;
const keep = (what, name, value) => Object.defineProperty(what, name, { value, configurable: true });

function filter(rule, test, parts = []) {
  Object.defineProperty(test, "rule", typeof rule === "function" ? { get: rule } : { value: rule });
  return Object.assign(test, { parts });
}

export const made = (test) => {
  if (typeof test !== "function") throw new TypeError("a filter must be a function");
  return test.rule ? test : filter(["ask"], (what) => test(what, what.client));
};

function several(kind, given) {
  const parts = given.map(made);
  const last = kind === "or";
  const look = (what, place) => {
    for (let n = place; n < parts.length; n++) {
      const found = parts[n](what);
      if (waits(found)) return found.then((found) => (Boolean(found) === last ? last : look(what, n + 1)));
      if (Boolean(found) === last) return last;
    }
    return !last;
  };
  return filter(() => [kind, ...parts.map((part) => part.rule)], (what) => look(what, 0), parts);
}

export const every = (...tests) => several("and", tests);
export const any = (...tests) => several("or", tests);
export const not = (test) => {
  const part = made(test);
  const turned = (what) => {
    const found = part(what);
    return waits(found) ? found.then((found) => !found) : !found;
  };
  return filter(() => ["not", part.rule], turned, [part]);
};

export const create = (test) => made(test);

export const field = (path, ...values) => {
  const steps = path.split(".");
  const fits = (found) => (values.length ? values.some((value) => same(value, found)) : found !== undefined && found !== null);
  return filter(values.length ? ["in", path, ...values] : ["there", path], (what) => fits(at(what, steps)));
};

export const command = (commands, prefixes = "./") => {
  const names = list(commands).map((name) => name.toLowerCase());
  const starts = prefixes?.length ? [...prefixes] : [""];
  return filter(["command", names, starts], (what) => {
    const text = words(what);
    const start = starts.find((one) => text.startsWith(one));
    const parts = start === undefined ? [] : text.slice(start.length).split(SPACE);
    if (!parts[0] || !names.includes(parts[0].split("@")[0].toLowerCase())) return false;
    keep(what, "command", parts.filter(Boolean));
    return true;
  });
};

export const regex = (pattern, flags) => {
  const ready = new RegExp(pattern, flags);
  return filter(["regex", ready.source, `${ready.flags}j`], (what) => {
    const found = words(what).match(ready);
    keep(what, "matches", found);
    return found !== null;
  });
};

export const contains = (parts) => {
  const wanted = list(parts).map((part) => part.toLowerCase());
  return filter(["contains", wanted], (what) => {
    const text = words(what).toLowerCase();
    return wanted.some((part) => text.includes(part));
  });
};

const nameOf = (who) => {
  if (typeof who !== "string") return Number(who);
  const name = who.trim().replace(/^(https?:\/\/)?(t|telegram)\.me\//, "").replace(/^@+/, "").toLowerCase();
  return /^-?\d+$/.test(name) ? Number(name) : name;
};

const people = (path) => (given = []) => {
  const who = new Set(list(given).map(nameOf));
  const watching = new Set();
  const changed = () => watching.forEach((tell) => tell());
  const test = filter(
    () => ["who", path, [...who]],
    (what) => {
      const found = at(what, [path]);
      if (!found) return false;
      return who.has(found.id) || (found.username && who.has(found.username.toLowerCase())) || (who.has("me") && found.id === what.client.me?.id);
    },
  );
  return Object.assign(test, {
    who,
    watching,
    add: (...more) => (more.forEach((one) => who.add(nameOf(one))), changed(), test),
    remove: (...gone) => (gone.forEach((one) => who.delete(nameOf(one))), changed(), test),
  });
};

export const user = people("from");
export const chat = people("chat");

export const all = every();
export const me = filter(["mine"], (what) => what.outgoing === true || at(what, ["from"])?.id === what.client.me?.id);
export const outgoing = me;
export const incoming = not(me);
export const bot = field("from.is_bot", true);
export const privateChat = field("chat.type", "private");
export const group = field("chat.type", "group", "supergroup");
export const channel = field("chat.type", "channel");
export const forum = field("chat.is_forum", true);
export const text = field("text");
export const caption = field("caption");
export const media = field("media_type");
export const photo = field("photo");
export const video = field("video");
export const audio = field("audio");
export const voice = field("voice");
export const document = field("document");
export const animation = field("animation");
export const sticker = field("sticker");
export const videoNote = field("video_note");
export const location = field("location");
export const venue = field("venue");
export const contact = field("contact");
export const poll = field("poll");
export const dice = field("dice");
export const mediaGroup = field("media_group_id");
export const mediaSpoiler = field("has_media_spoiler");
export const reply = field("reply_to_message");
export const quote = field("quote");
export const forwarded = field("forward_origin");
export const edited = field("edit_date");
export const mentioned = field("is_mentioned");
export const viaBot = field("via_bot");
export const senderChat = field("sender_chat");
export const topic = field("is_topic_message");
export const linkedChannel = field("is_automatic_forward");
export const service = field("service_type");
export const newChatMembers = field("new_chat_members");
export const leftChatMember = field("left_chat_member");
export const newChatTitle = field("new_chat_title");
export const newChatPhoto = field("new_chat_photo");
export const pinnedMessage = field("pinned_message");
