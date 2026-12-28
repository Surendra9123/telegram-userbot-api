#!/bin/bash
# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

folder=$(dirname "$(readlink -f "$0")")
setting() { sed -n "s/^ *$1 *= *[\"']\{0,1\}\([^\"' ]*\).*/\1/p" "$folder/data/.env" 2>/dev/null | tail -n 1; }
port=${PORT:-$(setting PORT)}
key=$(setting LOGIN_KEY)
host=$(setting LISTEN)
case $host in
  '' | 0.0.0.0) host=127.0.0.1 ;;
  ::) host=[::1] ;;
  *:*) host=[$host] ;;
esac
address=http://$host:${port:-8090}/login
id=
way=

part() { grep -oP "\"$1\":\"\K([^\"\\\\]|\\\\.)*" <<< "$answer" | head -n 1; }

send() {
  local extra=()
  [ -n "$id" ] && extra=(--data-urlencode "login=$id")
  answer=$(printf '%s' "$2" | curl -sS --max-time 90 "${extra[@]}" --data-urlencode "key@"<(printf '%s' "$key") --data-urlencode "$1@-" "$address") || {
    echo "The userbot API does not answer. Start it first: bash $folder/start"
    exit 1
  }
  if grep -q '^{"ok":true' <<< "$answer"; then
    id=$(part login)
    state=$(part state)
    way=$(part sent_by)
    return
  fi
  part description
  grep -q 'start again\|unknown or has expired' <<< "$answer" && { id= state=phone; }
}

ask() { IFS= read -r "${@:2}" -p "$1" text || exit 1; }

state=phone
while :; do
  case $state in
    phone)
      ask "Phone number with country code: "
      [ -n "$text" ] && send phone_number "$text"
      ;;
    code)
      ask "Code (sent by ${way:-Telegram}, empty to have it sent another way): "
      if [ -n "$text" ]; then send code "$text"; else send resend true; fi
      ;;
    password)
      ask "Password: " -s
      echo
      [ -n "$text" ] && send password "$text"
      ;;
    ready)
      echo "Logged in: $(part first_name). An account that logs in again keeps its token and its waiting updates."
      echo "Token: $(part token)"
      exit 0
      ;;
    *)
      echo "Unexpected answer: $answer"
      exit 1
      ;;
  esac
done
