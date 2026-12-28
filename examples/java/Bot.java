// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse.BodyHandlers;
import java.time.Duration;
import java.util.Map;
import java.util.UUID;

public class Bot {
    static final String API = System.getenv().getOrDefault("API", "http://127.0.0.1:8090");
    static final String TOKEN = System.getenv("TOKEN");
    static final HttpClient client = HttpClient.newBuilder().version(HttpClient.Version.HTTP_1_1).build();

    static JsonElement post(String method, String kind, String body) throws IOException, InterruptedException {
        var request = HttpRequest.newBuilder(URI.create(API + "/user" + TOKEN + "/" + method))
            .timeout(Duration.ofSeconds(90))
            .header("Content-Type", kind)
            .POST(HttpRequest.BodyPublishers.ofString(body))
            .build();
        while (true) {
            var answer = JsonParser.parseString(client.send(request, BodyHandlers.ofString()).body()).getAsJsonObject();
            if (answer.get("ok").getAsBoolean()) {
                return answer.get("result");
            }
            if (!answer.has("parameters")) {
                throw new IOException(answer.get("description").getAsString());
            }
            Thread.sleep(Duration.ofSeconds(answer.getAsJsonObject("parameters").get("retry_after").getAsLong()));
        }
    }

    static JsonElement call(String method, JsonObject params) throws IOException, InterruptedException {
        return post(method, "application/json", params.toString());
    }

    static JsonElement upload(String method, String field, String name, String data, Map<String, String> params) throws IOException, InterruptedException {
        var border = UUID.randomUUID().toString();
        var body = new StringBuilder();
        params.forEach((key, value) -> body.append("--%s\r\nContent-Disposition: form-data; name=\"%s\"\r\n\r\n%s\r\n".formatted(border, key, value)));
        body.append("--%s\r\nContent-Disposition: form-data; name=\"%s\"; filename=\"%s\"\r\n\r\n%s\r\n--%s--\r\n".formatted(border, field, name, data, border));
        return post(method, "multipart/form-data; boundary=" + border, body.toString());
    }

    static JsonObject text(Object chat, String text) {
        var params = new JsonObject();
        params.addProperty("chat_id", chat.toString());
        params.addProperty("text", text);
        return params;
    }

    static void onMessage(JsonObject message, long me) throws IOException, InterruptedException {
        var isPing = message.has("text") && message.get("text").getAsString().equals(".ping");
        if (isPing && message.has("from") && message.getAsJsonObject("from").get("id").getAsLong() == me) {
            var params = text(message.getAsJsonObject("chat").get("id"), "pong");
            var reply = new JsonObject();
            reply.add("message_id", message.get("message_id"));
            params.add("reply_parameters", reply);
            call("sendMessage", params);
        }
    }

    public static void main(String[] args) throws Exception {
        var me = call("getMe", new JsonObject()).getAsJsonObject();
        System.out.println("Logged in as " + me.get("first_name").getAsString());

        var hello = text("me", "Hello from <b>Java</b>");
        hello.addProperty("parse_mode", "HTML");
        call("sendMessage", hello);
        upload("sendDocument", "document", "hello.txt", "Hello from Java\n", Map.of("chat_id", "me", "caption", "A file from Java"));

        System.out.println("Write .ping in any chat, Ctrl+C ends the program");
        long offset = 0;
        while (true) {
            try {
                var params = new JsonObject();
                params.addProperty("offset", offset);
                params.addProperty("timeout", 50);
                for (var item : call("getUpdates", params).getAsJsonArray()) {
                    var update = item.getAsJsonObject();
                    offset = update.get("update_id").getAsLong() + 1;
                    if (update.has("message")) {
                        onMessage(update.getAsJsonObject("message"), me.get("id").getAsLong());
                    }
                }
            } catch (IOException error) {
                System.out.println("Problem: " + error);
                Thread.sleep(2000);
            }
        }
    }
}
