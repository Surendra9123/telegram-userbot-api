// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::edit::{change, place};
use super::history::{fetch, one_message};
use super::{content, markup};
use crate::accounts::{Account, ApiError};
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use crate::methods::set;
use crate::shapes::poll;
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn checklist(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let media = content::todo(me, params)?;
    change(me, params, json!({ "media": media })).await
}

pub async fn stop_poll(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let empty = json!({ "_": "textWithEntities", "text": "", "entities": [] });
    let poll = json!({ "_": "poll", "id": 0, "closed": true, "question": empty, "answers": [], "hash": 0 });
    let mut ask = json!({ "peer": chat, "id": id, "message": "", "media": { "_": "inputMediaPoll", "poll": poll } });
    markup::put(me, params, &mut ask)?;
    let answer = me.call("messages.editMessage", &ask).await.map_err(|e| match e.text.ends_with("MESSAGE_NOT_MODIFIED") {
        true => ApiError::bad("poll has already been closed"),
        false => plainly(e, "edit"),
    })?;
    poll_in(me, chat, id, &answer).await
}

pub async fn poll_in(me: &Rc<Account>, chat: i64, id: i64, answer: &Value) -> Result<Value, ApiError> {
    if let Some(update) = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateMessagePoll" && u["poll"].is_object()) {
        let whole = me.inbox.borrow_mut().recent.poll(update);
        return Ok(poll::poll(&whole, &me.peers.borrow()));
    }
    let mut message = one_message(me, chat, id).await?.unwrap_or(Value::Null);
    match message["poll"].take() {
        Value::Null => Err(ApiError::bad("message with poll not found")),
        poll => Ok(poll),
    }
}

pub async fn vote(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = place(me, params).await?;
    let wanted = params.ids("option_ids")?;
    let found = fetch(me, chat, &[id]).await?.into_iter().next().ok_or_else(|| ApiError::bad("message with poll not found"))?;
    let options = found["media"]["poll"]["answers"].as_array().ok_or_else(|| ApiError::bad("message with poll not found"))?;
    let pick = |n: &i64| usize::try_from(*n).ok().and_then(|n| options.get(n)).map(|o| o["option"].clone()).ok_or_else(|| ApiError::bad(format!("the poll has no option {n}.")));
    let picked: Vec<Value> = wanted.iter().map(pick).collect::<Result<_, _>>()?;
    let answer = me.call("messages.sendVote", &json!({ "peer": chat, "msg_id": id, "options": picked })).await.map_err(|e| plainly(e, "vote in"))?;
    poll_in(me, chat, id, &answer).await
}

pub async fn add_tasks(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let list = content::tasks(me, &params.whole("tasks")?.unwrap_or(Value::Null))?;
    set(me, "messages.appendTodoList", json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()?, "list": list })).await
}

pub async fn mark_tasks(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ids = |name: &str| if params.get(name).is_some() { params.ids(name) } else { Ok(Vec::new()) };
    let (done, open) = (ids("done_task_ids")?, ids("open_task_ids")?);
    if done.is_empty() && open.is_empty() {
        return Err(ApiError::bad("done_task_ids or open_task_ids is needed."));
    }
    set(me, "messages.toggleTodoCompleted", json!({ "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()?, "completed": done, "incompleted": open })).await
}
