#!/bin/bash
# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

program=${PROGRAM:-./userbot_api}
folder=${FOLDER:-my_data}
waiting=()
number=0

coproc API { exec "$program" pipe "$folder"; }
exec {out}>&"${API[1]}" {in}<&"${API[0]}"
trap exit INT

call() {
  local line
  printf '{"id":%d,"method":"%s","params":%s}\n' $((++number)) "$1" "${2:-{\}}" >&"$out"
  while IFS= read -r -u "$in" line; do
    if [ "$(jq .id <<< "$line")" != "$number" ]; then
      waiting+=("$line")
    elif [ "$(jq .ok <<< "$line")" = true ]; then
      result=$(jq -c .result <<< "$line")
      return
    else
      jq -r '"Problem: " + .description' <<< "$line" >&2
      return 1
    fi
  done
  exit 1
}

next() {
  if [ ${#waiting[@]} -gt 0 ]; then
    line=${waiting[0]}
    waiting=("${waiting[@]:1}")
  else
    IFS= read -r -u "$in" line
  fi
}

call getMe || exit 1
me=$result
echo "Logged in as $(jq -r .first_name <<< "$me")"

echo "Hello from Bash" > hello.txt
call sendMessage '{"chat_id":"me","text":"Hello from <b>Bash</b>, without a server","parse_mode":"HTML"}'
call sendDocument "$(jq -cn --arg file "file://$PWD/hello.txt" '{chat_id: "me", caption: "A file from Bash", document: $file}')"
rm hello.txt

echo "Write .ping in any chat, Ctrl+C ends the program"
call receiveUpdates '{"allowed_updates":["message"]}'
while next; do
  answer=$(jq -c --argjson me "$(jq .id <<< "$me")" '.update.message | select(.text == ".ping" and .from.id == $me) | {chat_id: .chat.id, text: "pong", reply_parameters: {message_id}}' <<< "$line")
  [ -z "$answer" ] || call sendMessage "$answer"
done
