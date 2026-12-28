// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"mime/multipart"
	"net/http"
	"os"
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

type Update struct {
	ID      int64    `json:"update_id"`
	Message *Message `json:"message"`
}

type Answer struct {
	OK          bool            `json:"ok"`
	Result      json.RawMessage `json:"result"`
	Description string          `json:"description"`
	Parameters  struct {
		RetryAfter int `json:"retry_after"`
	} `json:"parameters"`
}

var client = http.Client{Timeout: 90 * time.Second}

func post(method, kind string, body []byte, result any) error {
	api := os.Getenv("API")
	if api == "" {
		api = "http://127.0.0.1:8090"
	}
	for {
		response, err := client.Post(api+"/user"+os.Getenv("TOKEN")+"/"+method, kind, bytes.NewReader(body))
		if err != nil {
			return errors.Unwrap(err)
		}
		data, err := io.ReadAll(response.Body)
		response.Body.Close()
		if err != nil {
			return err
		}
		var answer Answer
		if err := json.Unmarshal(data, &answer); err != nil {
			return err
		}
		if answer.OK {
			if result == nil {
				return nil
			}
			return json.Unmarshal(answer.Result, result)
		}
		if answer.Parameters.RetryAfter == 0 {
			return errors.New(answer.Description)
		}
		time.Sleep(time.Duration(answer.Parameters.RetryAfter) * time.Second)
	}
}

func call(method string, params Params, result any) error {
	body, err := json.Marshal(params)
	if err != nil {
		return err
	}
	return post(method, "application/json", body, result)
}

func upload(method, field, name string, data []byte, params map[string]string) error {
	var body bytes.Buffer
	form := multipart.NewWriter(&body)
	for key, value := range params {
		form.WriteField(key, value)
	}
	file, err := form.CreateFormFile(field, name)
	if err != nil {
		return err
	}
	file.Write(data)
	form.Close()
	return post(method, form.FormDataContentType(), body.Bytes(), nil)
}

func onMessage(message *Message, me User) error {
	if message.Text != ".ping" || message.From.ID != me.ID {
		return nil
	}
	return call("sendMessage", Params{"chat_id": message.Chat.ID, "text": "pong", "reply_parameters": Params{"message_id": message.ID}}, nil)
}

func must(err error) {
	if err != nil {
		log.Fatal(err)
	}
}

func main() {
	var me User
	must(call("getMe", Params{}, &me))
	fmt.Println("Logged in as", me.FirstName)

	must(call("sendMessage", Params{"chat_id": "me", "text": "Hello from <b>Go</b>", "parse_mode": "HTML"}, nil))
	must(upload("sendDocument", "document", "hello.txt", []byte("Hello from Go\n"), map[string]string{"chat_id": "me", "caption": "A file from Go"}))

	fmt.Println("Write .ping in any chat, Ctrl+C ends the program")
	offset := int64(0)
	for {
		var updates []Update
		err := call("getUpdates", Params{"offset": offset, "timeout": 50}, &updates)
		for _, update := range updates {
			offset = update.ID + 1
			if update.Message != nil && err == nil {
				err = onMessage(update.Message, me)
			}
		}
		if err != nil {
			fmt.Println("Problem:", err)
			time.Sleep(2 * time.Second)
		}
	}
}
