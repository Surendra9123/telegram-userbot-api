---
title: Open it to others
about: Let strangers use your server: limits, HTTPS, and what to know before.
for: languages
---

1. Set `PUBLIC=yes`. That changes the usual values to careful ones, see the [settings](guide:settings). Every single one can still be set by hand.
2. Put a web server with HTTPS in front of it and leave `LISTEN` at 127.0.0.1. The program itself speaks plain HTTP: without HTTPS, everyone on the way can read tokens, login codes and passwords. Behind such a server all connections come from this server, so limit the connections per visitor there.
3. Set a `LOGIN_KEY`, unless everyone may log in, and an `ADMIN_KEY` for the [admin methods](guide:admin).

Uploads can be big and {getUpdates} can wait up to 50 seconds, so allow both in the settings of the web server.

## Caddy

This is enough, it gets the certificate itself:

```text
api.example.com {
    reverse_proxy 127.0.0.1:8090
}
```

## nginx

Inside the `server` block that has your certificate:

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
