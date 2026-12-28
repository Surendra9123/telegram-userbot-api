# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

require "json"
require "net/http"
require "stringio"

API = ENV.fetch("API", "http://127.0.0.1:8090")
TOKEN = ENV.fetch("TOKEN")

def call(method, file: nil, **params)
  uri = URI("#{API}/user#{TOKEN}/#{method}")
  loop do
    request = Net::HTTP::Post.new(uri)
    if file
      field, name, data = file
      fields = params.map { |key, value| [key.to_s, value.to_s] }
      request.set_form(fields + [[field, StringIO.new(data), { filename: name }]], "multipart/form-data")
    else
      request.content_type = "application/json"
      request.body = params.to_json
    end
    response = Net::HTTP.start(uri.host, uri.port, read_timeout: 90) { |http| http.request(request) }
    answer = JSON.parse(response.body)
    return answer["result"] if answer["ok"]
    wait = answer.dig("parameters", "retry_after")
    raise answer["description"] unless wait
    sleep wait
  end
end

def on_message(message, me)
  return unless message["text"] == ".ping" && message.dig("from", "id") == me["id"]
  call("sendMessage", chat_id: message["chat"]["id"], text: "pong", reply_parameters: { message_id: message["message_id"] })
end

$stdout.sync = true
me = call("getMe")
puts "Logged in as #{me["first_name"]}"

call("sendMessage", chat_id: "me", text: "Hello from <b>Ruby</b>", parse_mode: "HTML")
call("sendDocument", file: ["document", "hello.txt", "Hello from Ruby\n"], chat_id: "me", caption: "A file from Ruby")

puts "Write .ping in any chat, Ctrl+C ends the program"
offset = 0
begin
  loop do
    call("getUpdates", offset: offset, timeout: 50).each do |update|
      offset = update["update_id"] + 1
      on_message(update["message"], me) if update["message"]
    end
  rescue StandardError => error
    puts "Problem: #{error.message}"
    sleep 2
  end
rescue Interrupt
  exit
end
