# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio
import os

from aiogram import Bot, Dispatcher, F
from aiogram.client.session.aiohttp import AiohttpSession
from aiogram.client.telegram import TelegramAPIServer
from aiogram.types import BufferedInputFile, Message

API = os.environ.get("API", "http://127.0.0.1:8090")

bot = Bot(os.environ["TOKEN"], session=AiohttpSession(api=TelegramAPIServer.from_base(API)))
updates = Dispatcher()


@updates.message(F.text == ".ping", F.from_user.id == bot.id)
async def ping(message: Message):
    await message.reply("pong")


async def main():
    me = await bot.get_me()
    print("Logged in as", me.first_name)
    await bot.send_message("me", "Hello from <b>aiogram</b>", parse_mode="HTML")
    await bot.send_document("me", BufferedInputFile(b"Hello from aiogram\n", "hello.txt"), caption="A file from aiogram")
    print("Write .ping in any chat, Ctrl+C ends the program")
    await updates.start_polling(bot)


asyncio.run(main())
