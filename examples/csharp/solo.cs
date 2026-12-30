// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

using System.Diagnostics;
using System.Text.Json.Nodes;

string Setting(string name, string usual) => Environment.GetEnvironmentVariable(name) ?? usual;

var program = Process.Start(new ProcessStartInfo(Setting("PROGRAM", "./userbot_api"), ["pipe", Setting("FOLDER", "my_data")])
{
    RedirectStandardInput = true,
    RedirectStandardOutput = true,
})!;
var waiting = new Queue<JsonNode>();
var number = 0L;

async Task<JsonNode> Read() => JsonNode.Parse(await program.StandardOutput.ReadLineAsync() ?? throw new IOException("The program has ended."))!;

async Task<JsonNode> Call(string method, JsonObject? parameters = null)
{
    while (true)
    {
        var id = ++number;
        var request = new JsonObject { ["id"] = id, ["method"] = method, ["params"] = parameters?.DeepClone() ?? new JsonObject() };
        await program.StandardInput.WriteAsync(request.ToJsonString() + "\n");
        await program.StandardInput.FlushAsync();
        var line = await Read();
        while ((long?)line["id"] != id)
        {
            waiting.Enqueue(line);
            line = await Read();
        }
        if ((bool)line["ok"]!) return line["result"]!;
        var wait = (int?)line["parameters"]?["retry_after"];
        if (wait is null) throw new InvalidOperationException((string?)line["description"]);
        await Task.Delay(TimeSpan.FromSeconds(wait.Value));
    }
}

var me = await Call("getMe");
Console.WriteLine($"Logged in as {me["first_name"]}");

var file = Path.Combine(Path.GetTempPath(), "hello.txt");
await File.WriteAllTextAsync(file, "Hello from C#\n");
await Call("sendMessage", new() { ["chat_id"] = "me", ["text"] = "Hello from <b>C#</b>, without a server", ["parse_mode"] = "HTML" });
await Call("sendDocument", new() { ["chat_id"] = "me", ["caption"] = "A file from C#", ["document"] = "file://" + file });
File.Delete(file);

Console.WriteLine("Write .ping in any chat, Ctrl+C ends the program");
await Call("receiveUpdates", new() { ["allowed_updates"] = new JsonArray("message") });
while (true)
{
    var line = waiting.Count > 0 ? waiting.Dequeue() : await Read();
    if (line["description"] is { } problem) Console.WriteLine($"Problem: {problem}");
    if (line["update"]?["message"] is not { } message) continue;
    if ((string?)message["text"] != ".ping" || (long?)message["from"]?["id"] != (long)me["id"]!) continue;
    await Call("sendMessage", new()
    {
        ["chat_id"] = (long)message["chat"]!["id"]!,
        ["text"] = "pong",
        ["reply_parameters"] = new JsonObject { ["message_id"] = (long)message["message_id"]! },
    });
}
