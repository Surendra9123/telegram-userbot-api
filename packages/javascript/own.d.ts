// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

export type Who = number | string;
export type Source = Uint8Array | Blob | AsyncIterable<Uint8Array | string> | Iterator<Uint8Array | string>;
export type InputFile = string | URL | Source | { data: Source; name: string };
export type Progress = (done: number, total: number) => unknown;
export type Transfer = { progress?: Progress; signal?: AbortSignal };
export type Range = { offset?: number; limit?: number };
export type Test<T = any> = (what: T) => unknown;
export type Handler<T> = (what: T, client: Client) => unknown;
export type Place = { group?: number };
export type Handled<T> = [...Test<T>[], Handler<T>];
export type Placed<T> = [...Test<T>[], Handler<T>, Place];

export interface Filter<T = any> {
  (what: T): unknown;
  readonly rule: any[];
}

export interface People extends Filter {
  add(...who: Who[]): this;
  remove(...who: Who[]): this;
}

export interface TelegramObject {
  readonly fullName: string;
  readonly command: string[];
  readonly matches: RegExpMatchArray;
  stopPropagation(): never;
  continuePropagation(): never;
  [name: string]: any;
}

export interface Actions {
  call(method: string, params?: Record<string, any>): this;
}

export interface OwnMessage {
  readonly id: number;
  readonly isMine: boolean;
  download(path?: string, more?: Transfer): Promise<string>;
  download(more: Transfer): Promise<string>;
  stream(range?: Range): AsyncGenerator<Uint8Array>;
  ask(text: string, ...filtersAndMore: Asking): Promise<Message>;
}

export interface Options {
  apiId?: number | string;
  apiHash?: string;
  botToken?: string;
  phoneNumber?: string;
  password?: string;
  sessionString?: string;
  proxy?: string | Record<string, any> | (string | Record<string, any>)[];
  transport?: "abridged" | "intermediate" | "padded" | "full" | "obfuscated_abridged" | "obfuscated_intermediate" | "obfuscated_padded" | "default";
  testMode?: boolean;
  parseMode?: "HTML" | "MarkdownV2" | "Markdown";
  skipUpdates?: boolean;
  sleepThreshold?: number;
  inOrder?: boolean;
  workdir?: string;
  downloadDir?: string;
  plugins?: string | { root: string; include?: string[]; exclude?: string[] };
}

type Waiting = { timeout?: number; [name: string]: any };
type Asking = Test<Message>[] | [...Test<Message>[], Waiting];
type Life = [(client: Client) => unknown] | [(client: Client) => unknown, Place];
type Wrong = new (...given: any[]) => Error;
type Failed = (problem: any, what: any, client: Client) => unknown;
type More = { limit?: number; [name: string]: any };

export interface Client extends Methods, Handlers {}

export class Client {
  constructor(name?: string, options?: Options);
  readonly name: string;
  readonly me: User;
  onUpdate(kinds: string | string[], ...filters: Filter[]): Actions;
  onUpdate(kinds: string | string[], ...filtersAndHandler: Handled<any>): this;
  onUpdate(kinds: string | string[], ...filtersAndHandler: Placed<any>): this;
  onStart(...handler: Life): this;
  onStop(...handler: Life): this;
  onConnect(...handler: Life): this;
  onDisconnect(...handler: Life): this;
  onError(...errorsAndHandler: [...Wrong[], Failed]): this;
  onError(...errorsAndHandler: [...Wrong[], Failed, Place]): this;
  removeHandler(handler: ((...given: any[]) => unknown) | Actions): this;
  listen(...filtersAndMore: Test[] | [...Test[], { timeout?: number; kind?: string }]): Promise<any>;
  ask(chat_id: Who, text: string, ...filtersAndMore: Asking): Promise<Message>;
  start(): Promise<this>;
  stop(): Promise<void>;
  run(main?: (client: Client) => unknown): Promise<any>;
  call(method: string, params?: Record<string, any>): Promise<any>;
  invoke(method: string, params?: Record<string, any>): Promise<any>;
  download(what: TelegramObject | string, path?: string, more?: Transfer): Promise<string>;
  download(what: TelegramObject | string, more: Transfer): Promise<string>;
  stream(what: TelegramObject | string, range?: Range): AsyncGenerator<Uint8Array>;
  history(chat_id: Who, more?: More): AsyncGenerator<Message>;
  search(more?: More & { chat_id?: Who; query?: string }): AsyncGenerator<Message>;
  chats(more?: More): AsyncGenerator<ChatInfo>;
  members(chat_id: Who, more?: More): AsyncGenerator<ChatMember>;
}

export class ApiError extends Error {
  readonly description: string;
  readonly code: number;
  readonly retryAfter?: number;
  readonly proxyRefused: boolean;
}

export class OutcomeUnknown extends ApiError {}

export class StopPropagation extends Error {}
export class ContinuePropagation extends Error {}
export class TimeoutError extends Error {}

export namespace filters {
  function command(commands: string | string[], prefixes?: string | string[]): Filter;
  function regex(pattern: RegExp | string, flags?: string): Filter;
  function contains(words: string | string[]): Filter;
  function field(path: string, ...values: (string | number | boolean)[]): Filter;
  function user(users?: Who | Who[]): People;
  function chat(chats?: Who | Who[]): People;
  function create<T = any>(test: (what: T, client: Client) => unknown): Filter<T>;
  function every(...tests: Test[]): Filter;
  function any(...tests: Test[]): Filter;
  function not(test: Test): Filter;
  const all: Filter, me: Filter, outgoing: Filter, incoming: Filter, bot: Filter, privateChat: Filter, group: Filter, channel: Filter, forum: Filter;
  const text: Filter, caption: Filter, media: Filter, photo: Filter, video: Filter, audio: Filter, voice: Filter, document: Filter, animation: Filter;
  const sticker: Filter, videoNote: Filter, location: Filter, venue: Filter, contact: Filter, poll: Filter, dice: Filter, mediaGroup: Filter;
  const mediaSpoiler: Filter, reply: Filter, quote: Filter, forwarded: Filter, edited: Filter, mentioned: Filter, viaBot: Filter, senderChat: Filter;
  const topic: Filter, linkedChannel: Filter, service: Filter, newChatMembers: Filter, leftChatMember: Filter, newChatTitle: Filter;
  const newChatPhoto: Filter, pinnedMessage: Filter;
}
