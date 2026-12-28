# Userbot API

A local HTTP server that lets programs use Telegram **user accounts** the way the Bot API lets them use bots.
It speaks Telegram's own protocol (MTProto) itself. From grammers it only takes the list of Telegram's types (`source/schema/api.tl`).

It listens on `http://127.0.0.1:8090` and can only be reached from this server, until you [open it to others](#open-it-to-others).

## Start

    bash /root/userbot_api/start

The first start builds the program if it is not there yet (about 2 minutes; a missing Rust compiler is downloaded) and creates `data/.env` with every setting explained in it, the same as [.env.example](.env.example). Only `API_ID` and `API_HASH` from my.telegram.org must be filled in.

`start` starts the program again if it ever stops by itself. Ctrl+C ends it.

## Settings

All settings are in `data/.env`. Changes are in use after 2 seconds, without a restart; only `API_ID`, `API_HASH`, `LISTEN` and `PORT` need one. If something in the file is wrong, the log says what, and the old settings stay in use. `source/bin/userbot_api settings` prints a fresh file with all of them.

The third column is the usual value if `PUBLIC=yes`. 0 means no limit, except where a minimum is named.

| Setting | Usual | `PUBLIC` | Meaning |
|---|---|---|---|
| `LISTEN` | 127.0.0.1 | 127.0.0.1 | address to listen on, `0.0.0.0` or `::` for all. Others than this server's own need `PUBLIC=yes` |
| `PORT` | 8090 | 8090 | port to listen on |
| `CONNECTIONS` | 2 | 1 | connections to Telegram per account, 1 to 10 |
| `PUBLIC` | no | | strangers use this server, see [Open it to others](#open-it-to-others) |
| `LOCAL_FILES` | yes | no | accounts may send files of this server with `file:///path` |
| `LOCAL_ADDRESSES` | yes | no | webhooks and links may point to this server and its private network |
| `ADMIN_KEY` | | | opens the [admin methods](#admin-methods), at least 20 letters and digits |
| **Logins** | | | |
| `NEW_ACCOUNTS` | yes | yes | `no`: only accounts that are already here may log in |
| `LOGIN_KEY` | | | if set, `/login` wants it as `key=…` when a login begins, at least 8 letters and digits |
| `MAX_ACCOUNTS` | 0 | 1000 | accounts on this server |
| `LOGINS_PER_HOUR` | 0 | 100 | logins that may be started |
| `LOGINS_AT_ONCE` | 20 | 100 | unfinished logins, at least 1 |
| **Every account** | | | |
| `MAX_UPDATES` | 100000 | 10000 | updates that wait to be collected, at least 1 |
| `MAX_UPDATES_MB` | 128 | 16 | their size, at least 1 |
| `UPDATES_HOURS` | 24 | 24 | how long they wait, at least 1 |
| `REQUESTS_PER_SECOND` | 0 | 30 | requests to this API |
| `REQUESTS_AT_ONCE` | 0 | 50 | requests, uploads and downloads that run at the same time |
| `MESSAGES_PER_MINUTE` | 0 | 60 | messages sent, also by raw methods and webhook answers |
| `MAX_UPLOAD_MB` | 4000 | 50 | biggest file to send, 1 to 4000 |
| `MAX_DOWNLOAD_MB` | 4000 | 50 | biggest file to download, 1 to 4000 |
| `WEBHOOK_CONNECTIONS` | 1000 | 10 | most connections to one webhook, whatever `max_connections` says, 1 to 1000 |
| `KNOWN_PEOPLE` | 30000 | 10000 | people an account remembers, at least 100. Those not seen for the longest time are forgotten first |
| `KNOWN_PEOPLE_DAYS` | 90 | 90 | days a person or chat is remembered after it was last seen or used, 0: never forget. See [Access hashes](#access-hashes) |
| **Server and log** | | | |
| `HTTP_CONNECTIONS` | 0 | 2000 | open connections to this API |
| `ADDRESS_CONNECTIONS` | 0 | 100 | open connections from one IP address (for IPv6 one /64 network). This server itself is not counted |
| `MIN_FREE_DISK_MB` | 0 | 1000 | if less is free, new updates and big uploads are not stored |
| `LOG_LEVEL` | notice | notice | `info`, `notice`, `warning` or `error` |
| `LOG_MAX_MB` | 10 | 10 | size of `userbot_api.log` before a new one is begun, at least 1 |
| `LOG_BACKUPS` | 5 | 5 | older logs that are kept, 0 to 100 |
| `LOG_SCREEN` | yes | yes | show the log in the terminal too |

An account that goes over a limit gets error 429 with `retry_after`, or 413 or "file is too big" for a file.
`getLimits` shows an account its limits and how much of them is in use.

## Log in

The easy way asks for phone number, code and password. The program must be running:

    bash /root/userbot_api/login

Your own program can do the same. Every step is a request to `/login`. The answer says in `state` what comes next.

    curl -s localhost:8090/login -d phone_number=+15551234567
    {"ok":true,"result":{"login":"Xy…","state":"code","sent_by":"app","length":5}}

    curl -s localhost:8090/login -d login=Xy… -d code=12345
    {"ok":true,"result":{"login":"Xy…","state":"ready","token":"1001:AbC…","user":{…}}}

| `state` | What to send, always with `login=…` |
|---|---|
| `code` | `code=…`, or `resend=true` for another way of sending it |
| `password` | `password=…` (the account has two-step verification) |
| `qr` | nothing: show `url` as a QR code and scan it in Telegram under Settings > Devices. `timeout=20` waits for the scan. `url` changes every 30 seconds |
| `ready` | done, keep the `token` |

Other ways to begin:

* `qr=true` instead of a phone number
* `session=…` with a session string from Pyrogram, Kurigram or Telethon. The program the session came from should no longer use it.

A login that is not finished expires after 10 minutes. An account that logs in again keeps its token and its waiting updates, and gets what it missed. No restart is needed.

**A token gives full control of the account. Keep it like a password.**

## Requests

    http://127.0.0.1:8090/user<token>/<method>

GET or POST; parameters as query, form, multipart or JSON. The answers look like those of the Bot API:

    {"ok":true,"result":…}
    {"ok":false,"error_code":429,"description":"Too Many Requests: retry after 17","parameters":{"retry_after":17}}

`/bot<token>/<method>` works too, so Bot API libraries only need another server address. Tested with aiogram and grammY.

Ready programs in Python, JavaScript, PHP, Ruby, Go, Java, C#, Rust and Bash are in [examples](examples/README.md), also a small Python and JavaScript client that works much like Pyrogram or Kurigram.

| Method | Notes |
|---|---|
| `getMe` | the account |
| `sendMessage` | `chat_id` (number, `@username`, `t.me/…` link or `me`), `text`, `parse_mode` (HTML, MarkdownV2, Markdown), `entities`, `link_preview_options`, `disable_notification`, `protect_content`, `message_thread_id`, `reply_parameters`, `message_effect_id`, `schedule_date` |
| `sendPhoto`, `sendVideo`, `sendDocument`, `sendAudio`, `sendVoice`, `sendAnimation`, `sendVideoNote`, `sendSticker` | the file under `photo`, `video`, …; `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `thumbnail`, `duration`, `width`, `height`, `length`, `title`, `performer`, `supports_streaming`, `cover`, `start_timestamp`, `emoji`, `disable_content_type_detection`, and everything `sendMessage` knows about replies, topics, silence and `schedule_date` |
| `sendMediaGroup` | `media` with 1 to 10 parts of type `photo`, `video`, `audio` or `document` |
| `getFile` | `file_id`; the answer has `file_path` |
| `getUpdates` | `offset`, `limit`, `timeout` (up to 50), `allowed_updates` |
| `setWebhook` | `url`, `secret_token`, `max_connections` (40 if left out), `allowed_updates`, `drop_pending_updates`, `ip_address`, `certificate` |
| `deleteWebhook`, `getWebhookInfo` | as in the Bot API |
| `logOut` | ends the login at Telegram and deletes the account here |
| `getLimits` | the [limits](#settings) of this account and their use |

These work as in the Bot API, with the same parameters:

| About | Methods |
|---|---|
| other messages | `sendLocation` (also live), `sendVenue`, `sendContact`, `sendDice`, `sendPoll`, `sendChecklist`, `sendPaidMedia`, `sendChatAction` |
| changing messages | `editMessageText`, `editMessageCaption`, `editMessageMedia`, `editMessageLiveLocation`, `stopMessageLiveLocation`, `editMessageChecklist`, `stopPoll`, `deleteMessage`, `deleteMessages` |
| passing on | `forwardMessage`, `forwardMessages`, `copyMessage`, `copyMessages` |
| pins and reactions | `pinChatMessage`, `unpinChatMessage`, `unpinAllChatMessages`, `setMessageReaction`, `deleteMessageReaction`, `deleteAllMessageReactions` |
| chats | `getChat`, `leaveChat`, `setChatTitle`, `setChatDescription`, `setChatPhoto`, `deleteChatPhoto`, `setChatStickerSet`, `deleteChatStickerSet`, `getUserChatBoosts` |
| members | `getChatMember`, `getChatMemberCount`, `getChatAdministrators`, `banChatMember`, `unbanChatMember`, `restrictChatMember`, `promoteChatMember`, `setChatAdministratorCustomTitle`, `setChatMemberTag`, `setChatPermissions`, `banChatSenderChat`, `unbanChatSenderChat` |
| invite links | `exportChatInviteLink`, `createChatInviteLink`, `editChatInviteLink`, `createChatSubscriptionInviteLink`, `editChatSubscriptionInviteLink`, `revokeChatInviteLink`, `approveChatJoinRequest`, `declineChatJoinRequest` |
| topics | `createForumTopic`, `editForumTopic`, `closeForumTopic`, `reopenForumTopic`, `deleteForumTopic`, `unpinAllForumTopicMessages`, the same for the general topic, `getForumTopicIconStickers` |
| stickers and photos | `getStickerSet`, `getCustomEmojiStickers`, `getUserProfilePhotos` |
| the own profile | `getMyName`, `setMyName`, `getMyDescription`, `setMyDescription`, `getMyShortDescription`, `setMyShortDescription` (a user has only one description, the bio), `setMyProfilePhoto`, `removeMyProfilePhoto` |

A few of them can do more here:

* `getChat` also has `member_count`, `online_count`, `is_contact`, `is_blocked`, `common_chat_count`, `phone_number`, `pending_join_request_count`
* `deleteMessage`, `deleteMessages`: `revoke=false` deletes only for this account
* `pinChatMessage`: `only_for_me=true` in private chats
* `setMessageReaction`: `reaction` may simply be an emoji
* every method that sends, forwards or copies: `schedule_date` (Unix time), see [Later](#later)

And a few work differently, because Telegram treats users differently:

* `protect_content` has no effect: Telegram ignores it for users. `setChatProtectedContent` protects a whole chat.
* `getChatAdministrators` leaves out bots, unless `return_bots=true`
* checklists, and reactions in Saved Messages, need Telegram Premium

Methods that only make sense for bots (buttons, inline mode, payments, games, …) answer 400 "only bots can use this method, not user accounts".
Not built in are gifts, stories, live photos, rich messages, profile music and making sticker sets. `raw` below reaches them.

### Only for user accounts

| Method | Parameters | Answer |
|---|---|---|
| `getChats` | `limit` (up to 100), `archived`, `offset` | `chats` with `chat`, `last_message`, `unread_count`, `is_pinned`, `is_muted`, …, and `next_offset` for the next page |
| `getChatHistory` | `chat_id`, `limit` (up to 100), `offset_id` (older than this message), `offset_date`, `min_id`, `max_id`, `add_offset`, `message_thread_id` | `total_count`, `messages`, newest first |
| `getMessages` | `chat_id`, `message_ids` (up to 100) or `message_id` | the messages that exist |
| `searchMessages` | `query`, `chat_id` (all chats if left out), `filter`, `from_user_id`, `min_date`, `max_date`, `limit`, `offset_id`; for all chats `offset` | `total_count`, `messages`, `next_offset` |
| `readChatHistory` | `chat_id`, `message_id` (everything if left out), `message_thread_id` | |
| `joinChat` | `chat_id` (`@username`) or `invite_link` | `status`: `joined` or `requested`, `chat` |
| `getInviteLinkInfo` | `invite_link` | what is behind it, without joining |
| `getChatMembers` | `chat_id`, `limit` (up to 200), `offset`, `query`, `filter`: `recent`, `search`, `administrators`, `bots`, `contacts`, `restricted`, `banned` | `total_count`, `members` |
| `addChatMembers` | `chat_id`, `user_ids` | `missing_user_ids`: who could not be added because of their privacy settings |
| `getChatInviteLinks`, `getChatJoinRequests`, `getForumTopics` | `chat_id`, `limit` | |
| `createGroup` | `title`, `user_ids` | the new chat |
| `createSupergroup`, `createChannel` | `title`, `description`, `is_forum` | the new chat |
| `getContacts`, `addContact`, `deleteContacts` | `user_id` or `phone_number`, `first_name`, `last_name`; `user_ids` | |
| `blockUser`, `unblockUser`, `getCommonChats` | `user_id` | |
| `votePoll` | `chat_id`, `message_id`, `option_ids` | the poll |
| `setMyUsername` | `username` | |

`filter` of `searchMessages`: `photo`, `video`, `photo_video`, `document`, `url`, `animation`, `voice`, `audio`, `chat_photo`, `voice_or_video_note`, `video_note`, `mention`, `location`, `contact`, `pinned`, `poll`.

People, chats and messages:

| Method | Parameters | Answer |
|---|---|---|
| `resolvePeer` | `chat_id` (number, `@username`, link, `me`) or `phone_number` | `chat`, `access_hash` as text, and `input_peer` for the raw methods. See [Access hashes](#access-hashes) |
| `getUsers` | `user_ids` (up to 200) or `user_id` | the users that were found, with `status` (`online`, `offline`, `recently`, `last_week`, `last_month`, `long_ago`), `last_online_date`, `phone_number`, `is_contact`, `is_verified`, `is_deleted`, … |
| `getMessageLink` | `chat_id`, `message_id`, `in_thread` | the link to a message in a channel or supergroup |
| `getMessageByLink` | `link` (`t.me/name/5`, `t.me/c/123/5`, `tg://…`, also to a comment) | the message |
| `getDiscussionMessage` | `chat_id`, `message_id` of a post | the same post in the discussion group. Its comments: `getChatHistory` with the post as `message_thread_id` |
| `getMessageReactions` | `chat_id`, `message_id`, `limit`, `offset` | who reacted with what, `next_offset` |
| `getMessageViewers` | `chat_id`, `message_id` | who read an own message in a small group, and when |
| `translateText` | `to_language_code`, and `text` or `chat_id` with `message_id` or `message_ids` | `text`, `entities` |
| `checkUsername` | `username`, `chat_id` for the name of a chat | whether it is free |

The chat list and the settings of a chat:

| Method | Parameters |
|---|---|
| `archiveChat`, `unarchiveChat`, `pinChat`, `unpinChat` | `chat_id` |
| `muteChat`, `unmuteChat` | `chat_id`, `duration` in seconds or `until_date`; for good without both |
| `markChatUnread` | `chat_id`, `unread=false` takes the mark away |
| `readMentions`, `readReactions` | `chat_id`, `message_thread_id` |
| `saveDraft` | `chat_id`, `text`, `parse_mode`, `reply_parameters`; without `text` the draft is deleted |
| `deleteChatHistory` | `chat_id`, `max_id`, `keep_chat`; only for this account, unless `revoke=true` |
| `deleteChat` | `chat_id` of an own channel or group. **It is gone for all members** |
| `setSlowMode` | `chat_id`, `slow_mode_delay` |
| `setChatUsername` | `chat_id`, `username`; empty takes it away |
| `setChatProtectedContent` | `chat_id`, `has_protected_content` |
| `setChatMessageAutoDeleteTime` | `chat_id`, `message_auto_delete_time` in seconds, 0: never |
| `getSendAsChats`, `setSendAsChat` | `chat_id`, `sender_chat_id` |
| `setOnlineStatus` | `online` |

Using bots:

| Method | Parameters | Answer |
|---|---|---|
| `startBot` | `chat_id` of the bot, `start_parameter` | the sent message |
| `clickButton` | `chat_id`, `message_id`, and the button: `text`, or `row` and `column` from 0, or `callback_data` | `type`, `button`, and for `callback` the bot's answer: `text`, `show_alert`, `url`. A button of a reply keyboard sends its text |
| `getInlineBotResults` | `bot`, `query`, `offset`, `chat_id` | `query_id`, `results`, `next_offset` |
| `sendInlineBotResult` | `chat_id`, `query_id`, `result_id`, `hide_via_bot`, `reply_parameters`, `schedule_date` | the sent message |

Buttons under a message are in `reply_markup.inline_keyboard`, as in the Bot API. Data that is not text is in `callback_data_base64`. The keyboard of a bot is in `reply_keyboard`.

### Later

With `schedule_date`, Telegram keeps the message and sends it at that time, even if this server is off. In Saved Messages it is a reminder. The answer has `is_scheduled: true`, and the `message_id` only counts among the scheduled messages of the chat. A time less than 10 seconds ahead sends at once.

`getScheduledMessages` (`chat_id`, `message_ids` or all), `sendScheduledMessages` (now) and `deleteScheduledMessages` work with them.

### Access hashes

Telegram wants an access hash with every person and channel. This API looks after them: a number or a `@username` is enough everywhere, also in `raw`.

* It learns the hashes from everything Telegram sends, and stores them encrypted. They are only valid for this one account.
* A hash is kept for `KNOWN_PEOPLE_DAYS` (90) days after the person or chat was last seen in an update or used by a request.
* The date is written at most once in 24 hours for each of them, together for all of them, so the disk has little to do.
* What was forgotten is found again by its `@username`, in the list of the last 500 chats, or as soon as a message comes from there.

### Files

A file to send can be

* uploaded in a form: `curl -F chat_id=me -F photo=@cat.jpg …/sendPhoto`; other parameters can name it with `attach://<field>`
  (with curl, write a user name as `--form-string chat_id=@name`, because `-F` takes `@` for a file)
* a `file_id` from a message this account has seen
* a link, `http://…` or `https://…`, which this server then downloads
* a file on this server: `file:///root/cat.jpg` (never one from `data/`)

Files may have up to 2 GB, with Telegram Premium 4 GB.

To download, ask `getFile` and then fetch

    http://127.0.0.1:8090/file/user<token>/<file_path>

The file comes straight from Telegram and is not kept on this server. `Range` works, so a download can be resumed.
A `file_id` belongs to one account. It works as long as the message, profile or sticker set it came from exists.

### Any other method of Telegram

    curl -s localhost:8090/user<token>/raw/messages.getHistory -H 'Content-Type: application/json' -d '{"peer":"@telegram","limit":3}'

All 913 methods of layer 237 are there under the names from https://core.telegram.org/methods.

* Objects name their type in `_`: `{"_":"messageEntityBold","offset":0,"length":3}`
* Chats, users and channels may be a number, a `@username` or `me`
* Bytes are base64; numbers may also be sent as text
* `random_id` and `hash` are filled in, and reading methods have usual values for `limit` and `offset_…`

## Open it to others

1. Set `PUBLIC=yes`. That changes the usual values to the careful ones in the table above. Every single one can still be set by hand.
2. Put a web server with HTTPS in front of it (nginx, Caddy) and leave `LISTEN` at 127.0.0.1. The program itself speaks plain HTTP: without HTTPS, everyone on the way can read tokens, login codes and passwords. Behind such a server all connections come from this server, so limit the connections per visitor there.
   Uploads can be big and `getUpdates` can wait up to 50 seconds, so allow both in its settings.
3. Set a `LOGIN_KEY`, unless everyone may log in, and an `ADMIN_KEY`.

What to know before:

* Whoever runs the server can use every account on it. Its users have to trust you.
* All logins use your `API_ID`. If users misbehave, Telegram can limit or ban it, and with it every account.
* All accounts share this server's IP address.
* On disk an account needs at most about `MAX_UPDATES_MB`, usually much less, because waiting updates are stored compressed.

With `PUBLIC=yes`, strangers cannot read files of this server or reach programs inside its network: `file:///` is refused, and links and webhooks to private addresses or to this server's own ones too, also after a redirect.

### Admin methods

With an `ADMIN_KEY`, these answer under `http://127.0.0.1:8090/admin<key>/<method>`:

| Method | Parameters | |
|---|---|---|
| `getStats` | | accounts, requests, waiting updates, memory, disk |
| `getAccounts` | `offset`, `limit` (100, at most 1000) | the accounts with state, waiting updates, disk use, and the number and time of requests since the start (0 if there was none). Never their tokens |
| `getLimits` | `user_id` | limits of one account and their use |
| `setLimits` | `user_id`, and any setting of "Every account" in small letters | own limits for one account, `default` takes the general one again |
| `blockAccount`, `unblockAccount` | `user_id` | a blocked account gets error 403, and its updates are not kept |
| `removeAccount` | `user_id` | logs the account out and deletes its database |

    curl -s localhost:8090/admin<key>/setLimits -d user_id=1001 -d messages_per_minute=200 -d max_upload_mb=500

## Updates

| Kind | When |
|---|---|
| `message`, `edited_message`, `channel_post`, `edited_channel_post` | always, unless `allowed_updates` says otherwise |
| `deleted_messages` | on request: `message_ids`, and `chat` for channels and supergroups |
| `poll` | on request: new votes in a poll this account has seen |
| `message_reaction_count` | on request: the reactions to a message changed |
| `raw` | on request: everything as Telegram sends it |

Differences from the Bot API:

* Messages the account sends from other devices are reported with `"outgoing":true`, except in Saved Messages, where Telegram does not mark them. Messages sent through this API are not reported.
* `media_type` names the kind of media, also for kinds this API has no details for.
* `service_type` names the kind of a service message.
* `reply_to_message` is complete if the message was seen since the start, otherwise it has only `message_id`, `chat` and `date: 0`.

If Telegram refuses to hand out missed messages for a while ("flood wait"), new messages still come at once. The missed ones follow as soon as Telegram allows it, so in that case older messages can arrive after newer ones.

Updates are kept until a `getUpdates` with a higher `offset` confirms them or the webhook has taken them. The usual limits are those of the Bot API server: 24 hours, 100,000 updates and 128 MB per account, see [Settings](#settings). If the queue is full, the waiting updates stay and new ones are dropped until there is room; the log then says so every hour. `getWebhookInfo` shows in `pending_update_count` how many are waiting.

### Webhook

    curl -s localhost:8090/user<token>/setWebhook -d url=http://127.0.0.1:9000/updates

* Every update is a POST with JSON. Any 2xx answer takes it.
* Updates of one chat arrive in order, one after the other. Different chats are sent at the same time.
* An error is repeated after 1 second, then more and more slowly, at most every 60 seconds, or when `Retry-After` says so. Other chats go on.
* If the address cannot be reached, it is tried at least every 5 seconds. Updates wait up to 24 hours, within the limits above.
* After a crash an update may come a second time, with the same `update_id`.
* The answer may contain a method: `{"method":"sendMessage","chat_id":…,"text":…}`
* The webhook survives restarts. While it is set, `getUpdates` answers 409.

## What it takes care of

* Lost connections, outages, wrong clocks and changed servers: it connects again by itself.
* An account is never used over IPv4 and IPv6 at the same time, because Telegram cancels such a login for good. If one of the two is dead, all connections change to the other one after about 45 seconds.
* Missed updates: every gap in Telegram's numbering is noticed and fetched, also after a restart or a crash.
* Every update is stored before it is handed out, so a crash does not lose one.
* Uploads and downloads go on after a lost connection. They have their own connections, so messages do not wait for them.
* An expired `file_id` is renewed through the message, profile or sticker set it came from.
* Names: if a message mentions people or channels this account does not know yet, their names are fetched before the message is reported.
* A message is not sent twice if the connection breaks while sending: Telegram recognises the repeat by its number.
* A login Telegram refuses is tried again after 2 seconds, then every 30 seconds over a single connection. Until it works again:
  * the log says so every 10 minutes, with the command to log in again
  * methods answer 401
  * `getUpdates` still hands out the waiting updates, then answers 503, so a program that repeats after errors goes on by itself after the new login

## Limits

* Telegram bans user accounts that send in bulk or write to many strangers, much sooner than bots.
* An account can write to chats in its list, to people it has already exchanged messages with, and to anyone with a `@username`.
  People and channels that only showed up in a shared chat or in a forwarded message can be used by their number until the next start. The bare number of any other stranger gives "chat not found".
* User accounts cannot send buttons (`reply_markup`).
* After a very long break Telegram itself skips part of the missed updates. The log then says so.
* If Telegram's answer is lost for a raw method without `random_id`, the error says that it is unknown whether the request was carried out.

## Files

    start                 starts the program
    login                 logs an account in, or in again
    examples/             programs in many languages that use the API
    .env.example          every setting with its usual value, for a new data/.env
    data/.env             settings, `start` creates it
    data/accounts/        one encrypted database per account: login, known chats, waiting updates
    data/accounts.key     the key to them (secret!)
    data/userbot_api.log  log, older ones end in .1, .2 and so on
    source/setup          builds the program, `bash source/setup test` runs all tests
    source/src/engine     connections, encryption, key exchange
    source/src/schema     Telegram's types to JSON and back
    source/src/files      file ids, uploads, downloads, other data centers
    source/src/accounts   accounts, logins, known chats
    source/src/updates    order of the updates, gaps, getUpdates, webhook
    source/src/methods    the methods, text formatting, messages
    source/src/config.rs  the settings and their usual values
    source/src/limits.rs  what an account may use
    source/src/admin.rs   the admin methods
    source/src/http.rs    the HTTP server
    source/src/web.rs     links and webhooks, http and https
    source/src/store.rs   the databases
    source/src/safe.rs    their encryption
    source/src/pack.rs    their compression
    source/schema         `api.tl`, the list of Telegram's types, and `pack.words`, common pieces of updates for the compression.
                          Never change `pack.words`: stored updates could no longer be read

## Databases

Every account has its own file. Damage to one does not touch the others: what is still readable is moved to a new file, the old one stays as `….db.damaged`.

The files alone are useless without `data/accounts.key`. Whoever can read the whole `data` folder can use the accounts. If the key is lost, every account must log in again, so back up the key together with the folder.

## Tests

    bash /root/userbot_api/source/setup test

They run in a closed network against a fake Telegram and never touch real accounts.
The examples are tested along with it, as far as their languages are installed on the computer.
