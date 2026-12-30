# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

require "json"

class Solo
  def initialize(folder, program: ENV.fetch("PROGRAM", "./userbot_api"))
    @pipe = IO.popen([program, "pipe", folder], "r+")
    @number = 0
    @waiting = []
  end

  def call(method, **params)
    id = @number += 1
    @pipe.puts({ id: id, method: method, params: params }.to_json)
    @pipe.flush
    loop do
      line = read
      next @waiting << line if line["id"] != id
      return line["result"] if line["ok"]
      wait = line.dig("parameters", "retry_after") or raise line["description"]
      sleep wait
      return call(method, **params)
    end
  end

  def each_message
    call("receiveUpdates", allowed_updates: ["message"])
    loop do
      line = @waiting.shift || read
      yield line["update"]["message"] if line["update"]
      puts "Problem: #{line["description"]}" if line["ok"] == false
    end
  end

  private

  def read
    JSON.parse(@pipe.gets || raise("The program has ended."))
  end
end

$stdout.sync = true
app = Solo.new(ENV.fetch("FOLDER", "my_data"))
me = app.call("getMe")
puts "Logged in as #{me["first_name"]}"

app.call("sendMessage", chat_id: "me", text: "Hello from <b>Ruby</b>, without a server", parse_mode: "HTML")
app.call("sendDocument", chat_id: "me", caption: "A file from Ruby", document: "file://#{File.expand_path(__FILE__)}")

puts "Write .ping in any chat, Ctrl+C ends the program"
begin
  app.each_message do |message|
    next unless message["text"] == ".ping" && message.dig("from", "id") == me["id"]
    app.call("sendMessage", chat_id: message["chat"]["id"], text: "pong", reply_parameters: { message_id: message["message_id"] })
  end
rescue Interrupt
  exit
end
