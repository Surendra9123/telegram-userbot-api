// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

export type Who = number | string;
export type File = string | URL | Uint8Array | { data: Uint8Array; name: string };
export type Test = (message: Message) => unknown;

export interface TelegramObject {
  readonly fullName: string;
  [name: string]: any;
}

export interface OwnMessage {
  readonly id: number;
  readonly isMine: boolean;
  readonly command: string[];
  readonly matches: RegExpMatchArray;
  download(path?: string): Promise<string>;
}

export interface Options {
  apiId?: number | string;
  apiHash?: string;
  phoneNumber?: string;
  password?: string;
  sessionString?: string;
  parseMode?: "HTML" | "MarkdownV2" | "Markdown";
  skipUpdates?: boolean;
  sleepThreshold?: number;
  workdir?: string;
}

type Handler<T> = (what: T, client: Client) => unknown;
type More = { limit?: number; [name: string]: any };

export interface Client extends Methods {}

export class Client {
  constructor(name?: string, options?: Options);
  readonly name: string;
  readonly me: User;
  onMessage(...filtersAndHandler: [...Test[], Handler<Message>]): this;
  onEditedMessage(...filtersAndHandler: [...Test[], Handler<Message>]): this;
  onDeletedMessages(...filtersAndHandler: [...((what: DeletedMessages) => unknown)[], Handler<DeletedMessages>]): this;
  onUpdate(kinds: string | string[], ...filtersAndHandler: [...((what: any) => unknown)[], Handler<any>]): this;
  start(): Promise<this>;
  stop(): Promise<void>;
  run(main?: (client: Client) => unknown): Promise<any>;
  call(method: string, params?: Record<string, any>): Promise<any>;
  invoke(method: string, params?: Record<string, any>): Promise<any>;
  download(what: TelegramObject | string, path?: string): Promise<string>;
  history(chat_id: Who, more?: More): AsyncGenerator<Message>;
  search(more?: More & { chat_id?: Who; query?: string }): AsyncGenerator<Message>;
  chats(more?: More): AsyncGenerator<ChatInfo>;
  members(chat_id: Who, more?: More): AsyncGenerator<ChatMember>;
}

export class ApiError extends Error {
  readonly description: string;
  readonly code: number;
  readonly retryAfter?: number;
}

export namespace filters {
  function command(commands: string | string[], prefixes?: string | string[]): Test;
  function regex(pattern: RegExp | string): Test;
  function user(users: Who | Who[]): Test;
  function chat(chats: Who | Who[]): Test;
  function every(...tests: Test[]): Test;
  function any(...tests: Test[]): Test;
  function not(test: Test): Test;
  const all: Test, me: Test, incoming: Test, text: Test, caption: Test, photo: Test, video: Test, audio: Test, voice: Test, document: Test;
  const animation: Test, sticker: Test, videoNote: Test, location: Test, contact: Test, poll: Test, media: Test, reply: Test, forwarded: Test;
  const service: Test, edited: Test, privateChat: Test, group: Test, channel: Test, bot: Test, newChatMembers: Test, leftChatMember: Test;
}
