// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import { fields, methods, shortcuts, styled } from "./tables.js";

export const camel = (name) => name.replace(/_(\w)/g, (_, letter) => letter.toUpperCase());

export class TelegramObject {
  get fullName() {
    return this.title ?? [this.first_name, this.last_name].filter(Boolean).join(" ");
  }
}

class Message extends TelegramObject {
  get id() {
    return this.message_id;
  }

  get isMine() {
    return Boolean(this.outgoing) || (this.from !== undefined && this.from.id === this.client.me?.id);
  }

  download(path) {
    return this.client.download(this, path);
  }
}

const kinds = { Message, Object: TelegramObject };

function kindOf(name) {
  return (kinds[name] ??= { [name]: class extends TelegramObject {} }[name]);
}

export function wrap(value, kind, client) {
  if (Array.isArray(value)) return value.map((one) => wrap(one, kind.replace("[]", ""), client));
  if (!value || typeof value !== "object") return value;
  const out = Object.create(kindOf(kind).prototype);
  Object.defineProperty(out, "client", { value: client });
  const inside = fields[kind] ?? {};
  for (const [name, one] of Object.entries(value)) out[name] = inside[name] ? wrap(one, inside[name], client) : one;
  return out;
}

function params(name, given, bound) {
  const needed = methods[name][0].filter((one) => !(one in bound));
  const more = given.length > needed.length ? given[needed.length] : {};
  const out = { ...bound };
  needed.forEach((one, place) => (out[one] = given[place]));
  Object.assign(out, more);
  const missing = needed.find((one) => out[one] === undefined || out[one] === null);
  if (missing) throw new TypeError(`${name} needs ${needed.join(", ")}: ${missing} is missing`);
  return out;
}

export function addMethods(Client) {
  for (const [name, [, gives]] of Object.entries(methods)) {
    Client.prototype[name] = async function (...given) {
      return this.ask(name, params(name, given, {}), gives);
    };
  }
}

for (const [owner, all] of Object.entries(shortcuts)) {
  for (const [name, [method, bound]] of Object.entries(all)) {
    const places = Object.entries(bound).map(([one, path]) => [one, path.split(".")]);
    kindOf(owner).prototype[name] = async function (...given) {
      const known = Object.fromEntries(places.map(([one, path]) => [one, path.reduce((at, step) => at?.[step], this)]));
      return this.client.ask(method, params(method, given, known), methods[method][1]);
    };
  }
}

export function withStyle(name, given, style) {
  if (!style || !styled.has(name) || given.parse_mode || given.entities || given.caption_entities) return given;
  return { ...given, parse_mode: style };
}
