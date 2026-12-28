// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

using System.Text;
using System.Text.Json.Nodes;

var api = Environment.GetEnvironmentVariable("API") ?? "http://127.0.0.1:8090";
var token = Environment.GetEnvironmentVariable("TOKEN");
var client = new HttpClient { Timeout = TimeSpan.FromSeconds(90) };

async Task<JsonNode> Post(string method, Func<HttpContent> body)
{
    while (true)
    {
        using var response = await client.PostAsync($"{api}/user{token}/{method}", body());
        var answer = JsonNode.Parse(await response.Content.ReadAsStringAsync())!;
        if ((bool)answer["ok"]!) return answer["result"]!;
        var wait = (int?)answer["parameters"]?["retry_after"];
        if (wait is null) throw new InvalidOperationException((string?)answer["description"]);
        await Task.Delay(TimeSpan.FromSeconds(wait.Value));
    }
}

Task<JsonNode> Call(string method, JsonObject? parameters = null)
{
    var json = (parameters ?? []).ToJsonString();
    return Post(method, () => new StringContent(json, Encoding.UTF8, "application/json"));
}

async Task OnMessage(JsonNode message, long me)
{
    if ((string?)message["text"] != ".ping" || (long?)message["from"]?["id"] != me) return;
    await Call("sendMessage", new()
    {
        ["chat_id"] = (long)message["chat"]!["id"]!,
        ["text"] = "pong",
        ["reply_parameters"] = new JsonObject { ["message_id"] = (long)message["message_id"]! },
    });
}

var me = await Call("getMe");
Console.WriteLine($"Logged in as {me["first_name"]}");

await Call("sendMessage", new() { ["chat_id"] = "me", ["text"] = "Hello from <b>C#</b>", ["parse_mode"] = "HTML" });
await Post("sendDocument", () => new MultipartFormDataContent
{
    { new StringContent("me"), "chat_id" },
    { new StringContent("A file from C#"), "caption" },
    { new ByteArrayContent(Encoding.UTF8.GetBytes("Hello from C#\n")), "document", "hello.txt" },
});

Console.WriteLine("Write .ping in any chat, Ctrl+C ends the program");
long offset = 0;
while (true)
{
    try
    {
        foreach (var update in (await Call("getUpdates", new() { ["offset"] = offset, ["timeout"] = 50 })).AsArray())
        {
            offset = (long)update!["update_id"]! + 1;
            if (update["message"] is { } message) await OnMessage(message, (long)me["id"]!);
        }
    }
    catch (Exception error) when (error is HttpRequestException or TaskCanceledException or InvalidOperationException)
    {
        Console.WriteLine($"Problem: {error.Message}");
        await Task.Delay(2000);
    }
}
