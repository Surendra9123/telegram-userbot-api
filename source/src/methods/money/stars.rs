// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::methods::table::{listed, picked, put_yes};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn stars(me: &Rc<Account>) -> Result<Value, ApiError> {
    let answer = me.call("payments.getStarsStatus", &json!({ "peer": "me" })).await?;
    let mut out = json!({ "amount": answer["balance"]["amount"] });
    if let Some(small) = answer["balance"]["nanos"].as_i64().filter(|n| *n != 0) {
        out["nanostar_amount"] = small.into();
    }
    Ok(out)
}

pub fn subscriptions(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |s: &Value| {
        let mut out = picked(s, &[("subscription_id", "id"), ("expiration_date", "until_date"), ("subscription_period", "pricing.period"), ("star_count", "pricing.amount"), ("title", "title"), ("photo_url", "photo.url")]);
        if let Some(id) = chat_id_of(&s["peer"]) {
            out["chat"] = me.peers.borrow().chat(id);
        }
        for (name, there) in [("invite_link", "chat_invite_hash"), ("invoice_link", "invoice_slug")] {
            if let Some(part) = s[there].as_str() {
                out[name] = format!("https://t.me/{}{part}", if name == "invite_link" { "+" } else { "$" }).into();
            }
        }
        put_yes(&mut out, s, &[("is_canceled", "canceled"), ("can_be_reused", "can_refulfill"), ("is_balance_too_low", "missing_balance"), ("is_canceled_by_bot", "bot_canceled")]);
        out
    };
    let mut out = json!({ "star_count": answer["balance"]["amount"], "subscriptions": listed(&answer["subscriptions"], one) });
    if let Some(next) = answer["subscriptions_next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    out
}

pub fn code(me: &Rc<Account>, about: &Value) -> Value {
    let mut out = picked(about, &[("creation_date", "date"), ("day_count", "days"), ("use_date", "used_date"), ("giveaway_message_id", "giveaway_msg_id")]);
    out["is_from_giveaway"] = (about["via_giveaway"] == true).into();
    if let Some(id) = chat_id_of(&about["from_id"]) {
        out["creator"] = me.peers.borrow().chat(id);
    }
    if let Some(id) = about["to_id"].as_i64() {
        out["user"] = me.peers.borrow().user(id);
    }
    out
}

pub fn balance(answer: &Value) -> Value {
    let mut out = json!({ "amount": answer["balance"]["amount"] });
    if let Some(small) = answer["balance"]["nanos"].as_i64().filter(|n| *n != 0) {
        out["nanostar_amount"] = small.into();
    }
    out
}
