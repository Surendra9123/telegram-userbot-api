<?php
// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

$api = getenv('API') ?: 'http://127.0.0.1:8090';
$token = getenv('TOKEN');

function call(string $method, array $params = []): mixed
{
    global $api, $token;
    $hasFile = array_filter($params, fn ($value) => $value instanceof CURLStringFile || $value instanceof CURLFile);
    $request = curl_init("$api/user$token/$method");
    curl_setopt_array($request, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_TIMEOUT => 90,
        CURLOPT_POSTFIELDS => $hasFile ? $params : json_encode((object) $params),
        CURLOPT_HTTPHEADER => $hasFile ? [] : ['Content-Type: application/json'],
    ]);
    while (true) {
        $body = curl_exec($request);
        if ($body === false) {
            throw new RuntimeException(curl_error($request));
        }
        $answer = json_decode($body, true);
        if ($answer['ok']) {
            return $answer['result'];
        }
        $wait = $answer['parameters']['retry_after'] ?? 0;
        if (!$wait) {
            throw new RuntimeException($answer['description']);
        }
        sleep($wait);
    }
}

function onMessage(array $message, array $me): void
{
    if (($message['text'] ?? '') === '.ping' && ($message['from']['id'] ?? 0) === $me['id']) {
        call('sendMessage', [
            'chat_id' => $message['chat']['id'],
            'text' => 'pong',
            'reply_parameters' => ['message_id' => $message['message_id']],
        ]);
    }
}

$me = call('getMe');
echo "Logged in as {$me['first_name']}\n";

call('sendMessage', ['chat_id' => 'me', 'text' => 'Hello from <b>PHP</b>', 'parse_mode' => 'HTML']);
call('sendDocument', [
    'chat_id' => 'me',
    'caption' => 'A file from PHP',
    'document' => new CURLStringFile("Hello from PHP\n", 'hello.txt', 'text/plain'),
]);

echo "Write .ping in any chat, Ctrl+C ends the program\n";
$offset = 0;
while (true) {
    try {
        foreach (call('getUpdates', ['offset' => $offset, 'timeout' => 50]) as $update) {
            $offset = $update['update_id'] + 1;
            if (isset($update['message'])) {
                onMessage($update['message'], $me);
            }
        }
    } catch (RuntimeException $error) {
        echo "Problem: {$error->getMessage()}\n";
        sleep(2);
    }
}
