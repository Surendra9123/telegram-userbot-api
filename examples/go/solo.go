// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

package main

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"os"
	"os/exec"
	"path/filepath"
	"time"
)

type Params map[string]any

type User struct {
	ID        int64  `json:"id"`
	FirstName string `json:"first_name"`
}

type Message struct {
	ID   int64  `json:"message_id"`
	Text string `json:"text"`
	From User   `json:"from"`
	Chat struct {
		ID int64 `json:"id"`
	} `json:"chat"`
}

type Line struct {
	ID     int64           `json:"id"`
	OK     *bool           `json:"ok"`
	Result json.RawMessage `json:"result"`
	Update struct {
		Message *Message `json:"message"`
	} `json:"update"`
	Description string `json:"description"`
	Parameters  struct {
		RetryAfter int `json:"retry_after"`
	} `json:"parameters"`
}

type Solo struct {
	in      io.Writer
	out     *bufio.Reader
	number  int64
	waiting []Line
}

func setting(name, usual string) string {
	if value := os.Getenv(name); value != "" {
		return value
	}
	return usual
}

func start(folder string) (*Solo, error) {
	program := exec.Command(setting("PROGRAM", "./userbot_api"), "pipe", folder)
	program.Stderr = os.Stderr
	in, _ := program.StdinPipe()
	out, _ := program.StdoutPipe()
	return &Solo{in: in, out: bufio.NewReader(out)}, program.Start()
}

func (s *Solo) read() (Line, error) {
	var line Line
	data, err := s.out.ReadBytes('\n')
	if err != nil {
		return line, errors.New("the program has ended")
	}
	return line, json.Unmarshal(data, &line)
}

func (s *Solo) call(method string, params Params, result any) error {
	s.number++
	id := s.number
	request, err := json.Marshal(Params{"id": id, "method": method, "params": params})
	if err != nil {
		return err
	}
	if _, err := s.in.Write(append(request, '\n')); err != nil {
		return err
	}
	for {
		line, err := s.read()
		switch {
		case err != nil:
			return err
		case line.ID != id:
			s.waiting = append(s.waiting, line)
		case *line.OK && result != nil:
			return json.Unmarshal(line.Result, result)
		case *line.OK:
			return nil
		case line.Parameters.RetryAfter == 0:
			return errors.New(line.Description)
		default:
			time.Sleep(time.Duration(line.Parameters.RetryAfter) * time.Second)
			return s.call(method, params, result)
		}
	}
}

func (s *Solo) next() (Line, error) {
	if len(s.waiting) == 0 {
		return s.read()
	}
	line := s.waiting[0]
	s.waiting = s.waiting[1:]
	return line, nil
}

func must(err error) {
	if err != nil {
		log.Fatal(err)
	}
}

func main() {
	app, err := start(setting("FOLDER", "my_data"))
	must(err)
	var me User
	must(app.call("getMe", Params{}, &me))
	fmt.Println("Logged in as", me.FirstName)

	file := filepath.Join(os.TempDir(), "hello.txt")
	must(os.WriteFile(file, []byte("Hello from Go\n"), 0o600))
	must(app.call("sendMessage", Params{"chat_id": "me", "text": "Hello from <b>Go</b>, without a server", "parse_mode": "HTML"}, nil))
	must(app.call("sendDocument", Params{"chat_id": "me", "caption": "A file from Go", "document": "file://" + file}, nil))

	fmt.Println("Write .ping in any chat, Ctrl+C ends the program")
	must(app.call("receiveUpdates", Params{"allowed_updates": []string{"message"}}, nil))
	for {
		line, err := app.next()
		must(err)
		if line.OK != nil && !*line.OK {
			fmt.Println("Problem:", line.Description)
		}
		if message := line.Update.Message; message != nil && message.Text == ".ping" && message.From.ID == me.ID {
			must(app.call("sendMessage", Params{"chat_id": message.Chat.ID, "text": "pong", "reply_parameters": Params{"message_id": message.ID}}, nil))
		}
	}
}
