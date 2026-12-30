// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import com.google.gson.Gson;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.Writer;
import java.nio.file.Files;
import java.time.Duration;
import java.util.ArrayDeque;
import java.util.List;
import java.util.Map;

public class Solo {
    final Writer in;
    final BufferedReader out;
    final ArrayDeque<JsonObject> waiting = new ArrayDeque<>();
    long number = 0;

    Solo(String folder) throws IOException {
        var program = System.getenv().getOrDefault("PROGRAM", "./userbot_api");
        var process = new ProcessBuilder(program, "pipe", folder).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        in = process.outputWriter();
        out = process.inputReader();
    }

    JsonObject read() throws IOException {
        var line = out.readLine();
        if (line == null) {
            throw new IOException("The program has ended.");
        }
        return JsonParser.parseString(line).getAsJsonObject();
    }

    JsonElement call(String method, Map<String, ?> params) throws IOException, InterruptedException {
        while (true) {
            var id = ++number;
            in.write(new Gson().toJson(Map.of("id", id, "method", method, "params", params)) + "\n");
            in.flush();
            var line = read();
            while (!line.has("id") || line.get("id").getAsLong() != id) {
                waiting.add(line);
                line = read();
            }
            if (line.get("ok").getAsBoolean()) {
                return line.get("result");
            }
            if (!line.has("parameters")) {
                throw new IOException(line.get("description").getAsString());
            }
            Thread.sleep(Duration.ofSeconds(line.getAsJsonObject("parameters").get("retry_after").getAsLong()));
        }
    }

    JsonObject next() throws IOException {
        return waiting.isEmpty() ? read() : waiting.remove();
    }

    public static void main(String[] args) throws Exception {
        var app = new Solo(System.getenv().getOrDefault("FOLDER", "my_data"));
        var me = app.call("getMe", Map.of()).getAsJsonObject();
        System.out.println("Logged in as " + me.get("first_name").getAsString());

        var file = Files.writeString(Files.createTempFile("hello", ".txt"), "Hello from Java\n");
        app.call("sendMessage", Map.of("chat_id", "me", "text", "Hello from <b>Java</b>, without a server", "parse_mode", "HTML"));
        app.call("sendDocument", Map.of("chat_id", "me", "caption", "A file from Java", "document", "file://" + file));
        Files.delete(file);

        System.out.println("Write .ping in any chat, Ctrl+C ends the program");
        app.call("receiveUpdates", Map.of("allowed_updates", List.of("message")));
        while (true) {
            var line = app.next();
            if (!line.has("update")) {
                System.out.println("Problem: " + line.get("description").getAsString());
                continue;
            }
            var message = line.getAsJsonObject("update").getAsJsonObject("message");
            var isPing = message.has("text") && message.get("text").getAsString().equals(".ping");
            if (isPing && message.has("from") && message.getAsJsonObject("from").get("id").equals(me.get("id"))) {
                app.call("sendMessage", Map.of(
                    "chat_id", message.getAsJsonObject("chat").get("id"),
                    "text", "pong",
                    "reply_parameters", Map.of("message_id", message.get("message_id"))));
            }
        }
    }
}
