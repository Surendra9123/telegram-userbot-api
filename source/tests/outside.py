# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import http.server, json, socket, sys, threading

OWN = "93.184.1.2"
PROGRAM = ("93.184.1.1", 8090)
PLACES = {"/inside": "http://127.0.0.1:8082/doc", "/own": f"http://{PROGRAM[0]}:8090/", "/mapped": "http://[::ffff:127.0.0.1]:8082/doc"}
hooks = []


class Site(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def answer(self, status, body=b"", **headers):
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name.replace("_", "-"), value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path in PLACES:
            return self.answer(302, Location=PLACES[self.path])
        self.answer(200, b"x" * int(self.path.rsplit("/", 1)[1]), Content_Type="application/pdf")

    def do_POST(self):
        hooks.append(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        self.answer(200)

    def log_message(self, *_):
        pass


def connect(count):
    lines, found = [], {}
    for _ in range(count):
        line = socket.create_connection(PROGRAM, 5)
        lines.append(line)
        line.sendall(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
        status = line.recv(1000).split(b" ")[1].decode()
        found[status] = found.get(status, 0) + 1
    for line in lines:
        line.close()
    return found


server = http.server.ThreadingHTTPServer(("0.0.0.0", 80), Site)
threading.Thread(target=server.serve_forever, daemon=True).start()
print(json.dumps("ready"), flush=True)
for command in sys.stdin:
    what, _, number = command.strip().partition(" ")
    print(json.dumps(connect(int(number)) if what == "connect" else hooks), flush=True)
