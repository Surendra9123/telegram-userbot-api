---
title: Open it to others
description: Run the API for other people, with limits and admin methods
nav_order: 10
---

# Open it to others

1. Set `PUBLIC=yes`. That changes the usual values to the careful ones in the third column of the [settings](settings.md). Every single one can still be set by hand.
2. Put a web server with HTTPS in front of it (nginx, Caddy) and leave `LISTEN` at 127.0.0.1. The program itself speaks plain HTTP: without HTTPS, everyone on the way can read tokens, login codes and passwords. Behind such a server all connections come from this server, so limit the connections per visitor there.
   Uploads can be big and `getUpdates` can wait up to 50 seconds, so allow both in its settings.
3. Set a `LOGIN_KEY`, unless everyone may log in, and an `ADMIN_KEY`.

With Caddy this is enough, it gets the certificate itself:

```text
api.example.com {
    reverse_proxy 127.0.0.1:8090
}
```

With nginx, inside the `server` block that has your certificate:

```nginx
location / {
    proxy_pass http://127.0.0.1:8090;
    proxy_read_timeout 120s;
    proxy_request_buffering off;
    proxy_buffering off;
    client_max_body_size 4g;
}
```

## What to know before

* Whoever runs the server can use every account on it. Its users have to trust you.
* All logins use your `API_ID`. If users misbehave, Telegram can limit or ban it, and with it every account.
* All accounts share this server's IP address.
* On disk an account needs at most about `MAX_UPDATES_MB`, usually much less, because waiting updates are stored compressed.

With `PUBLIC=yes`, strangers cannot read files of this server or reach programs inside its network: `file:///` is refused, and links and webhooks to private addresses or to this server's own ones too, also after a redirect.

## Admin methods

With an `ADMIN_KEY`, these answer under `http://127.0.0.1:8090/admin<key>/<method>`:

| Method | Parameters | |
|---|---|---|
| `getStats` | | accounts, requests, waiting updates, memory, disk |
| `getAccounts` | `offset`, `limit` (100, at most 1000) | the accounts with state, waiting updates, disk use, and the number and time of requests since the start (0 if there was none). Never their tokens |
| `getLimits` | `user_id` | limits of one account and their use |
| `setLimits` | `user_id`, and any setting of "Every account" in small letters | own limits for one account, `default` takes the general one again |
| `blockAccount`, `unblockAccount` | `user_id` | a blocked account gets error 403, and its updates are not kept |
| `removeAccount` | `user_id` | logs the account out and deletes its database |

```bash
curl -s localhost:8090/admin<key>/setLimits -d user_id=1001 -d messages_per_minute=200 -d max_upload_mb=500
```
