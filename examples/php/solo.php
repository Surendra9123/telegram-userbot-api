<?php
// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

class Solo
{
    private $process;
    private array $pipes = [];
    private array $waiting = [];
    private int $number = 0;

    public function __construct(string $folder)
    {
        $program = getenv('PROGRAM') ?: './userbot_api';
        $this->process = proc_open([$program, 'pipe', $folder], [['pipe', 'r'], ['pipe', 'w'], STDERR], $this->pipes);
    }

    private function read(): array
    {
        $line = fgets($this->pipes[1]);
        return $line === false ? throw new RuntimeException('The program has ended.') : json_decode($line, true);
    }

    public function call(string $method, array $params = []): mixed
    {
        while (true) {
            $id = ++$this->number;
            fwrite($this->pipes[0], json_encode(['id' => $id, 'method' => $method, 'params' => (object) $params]) . "\n");
            while (($line = $this->read()) && ($line['id'] ?? 0) !== $id) {
                $this->waiting[] = $line;
            }
            if ($line['ok']) {
                return $line['result'];
            }
            $wait = $line['parameters']['retry_after'] ?? throw new RuntimeException($line['description']);
            sleep($wait);
        }
    }

    public function messages(): Generator
    {
        $this->call('receiveUpdates', ['allowed_updates' => ['message']]);
        while (true) {
            $line = array_shift($this->waiting) ?? $this->read();
            if (isset($line['update'])) {
                yield $line['update']['message'];
            } elseif (!($line['ok'] ?? true)) {
                echo "Problem: {$line['description']}\n";
            }
        }
    }
}

$app = new Solo(getenv('FOLDER') ?: 'my_data');
$me = $app->call('getMe');
echo "Logged in as {$me['first_name']}\n";

$app->call('sendMessage', ['chat_id' => 'me', 'text' => 'Hello from <b>PHP</b>, without a server', 'parse_mode' => 'HTML']);
$app->call('sendDocument', ['chat_id' => 'me', 'caption' => 'A file from PHP', 'document' => 'file://' . __FILE__]);

echo "Write .ping in any chat, Ctrl+C ends the program\n";
foreach ($app->messages() as $message) {
    if (($message['text'] ?? '') === '.ping' && ($message['from']['id'] ?? 0) === $me['id']) {
        $app->call('sendMessage', [
            'chat_id' => $message['chat']['id'],
            'text' => 'pong',
            'reply_parameters' => ['message_id' => $message['message_id']],
        ]);
    }
}
