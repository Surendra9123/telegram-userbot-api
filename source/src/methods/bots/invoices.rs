// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::inline::{query_id, say, web};
use crate::accounts::{Account, ApiError};
use crate::methods::messages::{media, send};
use crate::methods::params::{person, Params};
use crate::schema::decode::base64_of;
use crate::schema::encode::{number, truth};
use serde_json::{json, Value};
use std::rc::Rc;

fn verdict(params: &Params) -> Result<Option<String>, ApiError> {
    match (params.get("ok").and_then(truth), params.whole_text("error_message")) {
        (Some(true), _) => Ok(None),
        (Some(false), Some(why)) => Ok(Some(why)),
        (Some(false), None) => Err(ApiError::bad("error_message is empty")),
        (None, _) => Err(ApiError::bad("ok is empty")),
    }
}

pub async fn answer_checkout(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "query_id": query_id(params, "pre_checkout_query_id")? });
    match verdict(params)? {
        None => ask["success"] = true.into(),
        Some(why) => ask["error"] = why.into(),
    }
    say(me, "messages.setBotPrecheckoutResults", ask).await
}

fn prices(given: &Value) -> Result<Vec<Value>, ApiError> {
    let wrong = || ApiError::bad("prices must be a list of parts with label and amount.");
    let one = |p: &Value| Ok(json!({ "_": "labeledPrice", "label": p["label"].as_str().ok_or_else(wrong)?, "amount": number(&p["amount"]).ok_or_else(wrong)? }));
    given.as_array().filter(|p| !p.is_empty()).ok_or_else(wrong)?.iter().map(one).collect()
}

pub async fn answer_shipping(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "query_id": query_id(params, "shipping_query_id")? });
    match verdict(params)? {
        Some(why) => ask["error"] = why.into(),
        None => {
            let options = params.whole("shipping_options")?.unwrap_or(Value::Null);
            let one = |o: &Value| Ok(json!({ "_": "shippingOption", "id": o["id"], "title": o["title"], "prices": prices(&o["prices"])? }));
            ask["shipping_options"] = options.as_array().into_iter().flatten().map(one).collect::<Result<Vec<_>, ApiError>>()?.into();
        }
    }
    say(me, "messages.setBotShippingResults", ask).await
}

fn bill(params: &Params) -> Result<Value, ApiError> {
    let mut invoice = json!({ "_": "invoice", "currency": params.needed("currency")?, "prices": prices(&params.whole("prices")?.unwrap_or(Value::Null))? });
    let flags = [
        ("need_name", "name_requested"),
        ("need_phone_number", "phone_requested"),
        ("need_email", "email_requested"),
        ("need_shipping_address", "shipping_address_requested"),
        ("send_phone_number_to_provider", "phone_to_provider"),
        ("send_email_to_provider", "email_to_provider"),
        ("is_flexible", "flexible"),
    ];
    for (name, there) in flags {
        if params.flag(name) {
            invoice[there] = true.into();
        }
    }
    if let Some(most) = params.int("max_tip_amount").filter(|n| *n > 0) {
        invoice["max_tip_amount"] = most.into();
        invoice["suggested_tip_amounts"] = params.whole("suggested_tip_amounts")?.unwrap_or_else(|| json!([]));
    }
    if let Some(period) = params.int("subscription_period").filter(|n| *n > 0) {
        invoice["subscription_period"] = period.into();
    }
    let payload = params.whole_text("payload").ok_or_else(|| ApiError::bad("payload is empty"))?;
    let mut out = json!({
        "_": "inputMediaInvoice", "title": params.needed("title")?, "description": params.needed("description")?, "invoice": invoice,
        "payload": base64_of(payload.as_bytes()), "provider_data": { "_": "dataJSON", "data": params.whole_text("provider_data").unwrap_or_else(|| "{}".into()) },
    });
    for (name, there) in [("provider_token", "provider"), ("start_parameter", "start_param")] {
        if let Some(text) = params.text(name) {
            out[there] = text.into();
        }
    }
    if let Some(url) = params.text("photo_url") {
        let size = (params.int("photo_width").unwrap_or(0), params.int("photo_height").unwrap_or(0));
        out["photo"] = web(&url, "image/jpeg", Some(size).filter(|s| s.0 > 0 && s.1 > 0));
        out["photo"]["size"] = params.int("photo_size").unwrap_or(0).into();
    }
    Ok(out)
}

pub async fn invoice(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = send::chat(me, params)?;
    me.find_chat(chat).await?;
    let mut ask = json!({ "media": bill(params)? });
    if params.get("caption").is_some() {
        media::caption(me, params, &mut ask)?;
    }
    media::sent(me, params, ask, "invoice").await
}

pub async fn invoice_link(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = say(me, "payments.exportInvoice", json!({ "invoice_media": bill(params)? })).await?;
    Ok(answer["url"].clone())
}

pub async fn refund(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let user = person(me, params, "user_id").await?;
    say(me, "payments.refundStarsCharge", json!({ "user_id": user, "charge_id": params.needed("telegram_payment_charge_id")? })).await?;
    Ok(true.into())
}
