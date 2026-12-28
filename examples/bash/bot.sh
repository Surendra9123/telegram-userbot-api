#!/bin/bash
# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

API=${API:-http://127.0.0.1:8090}
: "${TOKEN:?}"
trap exit INT

call() {
  local method=$1 answer wait
  shift
  while :; do
    answer=$(curl -sS -m 90 -K <(printf 'url = "%s/user%s/%s"\n' "$API" "$TOKEN" "$method") "$@") || return 1
    [ "$(jq -r .ok <<< "$answer")" = true ] && { jq -c .result <<< "$answer"; return; }
    wait=$(jq -r '.parameters.retry_after // empty' <<< "$answer")
    [ -n "$wait" ] || { jq -r '"Problem: " + .description' <<< "$answer" >&2; return 1; }
    sleep "$wait"
  done
}

me=$(call getMe) || exit 1
echo "Logged in as $(jq -r .first_name <<< "$me")"

call sendMessage --form-string chat_id=me --form-string 'text=Hello from <b>Bash</b>' --form-string parse_mode=HTML > /dev/null
echo "Hello from Bash" | call sendDocument --form-string chat_id=me --form-string 'caption=A file from Bash' -F 'document=@-;filename=hello.txt' > /dev/null

echo "Write .ping in any chat, Ctrl+C ends the program"
offset=0
while :; do
  updates=$(call getUpdates -d offset="$offset" -d timeout=50) || { sleep 2; continue; }
  offset=$(jq --argjson old "$offset" 'if length > 0 then last.update_id + 1 else $old end' <<< "$updates")
  pings=$(jq -c --argjson me "$(jq .id <<< "$me")" '.[].message | select(.text == ".ping" and .from.id == $me) | {chat_id: .chat.id, text: "pong", reply_parameters: {message_id}}' <<< "$updates")
  while read -r answer; do
    [ -z "$answer" ] || call sendMessage --json "$answer" > /dev/null
  done <<< "$pings"
done
