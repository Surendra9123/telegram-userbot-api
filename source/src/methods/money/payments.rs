// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{Account, ApiError};
use crate::methods::account::password::signed;
use crate::methods::errors::plainly;
use crate::methods::params::{target, Params};
use crate::methods::table::{last_part, listed, picked, sent};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn form(me: &Rc<Account>, invoice: &Value) -> Result<Value, ApiError> {
    me.call("payments.getPaymentForm", &json!({ "invoice": invoice })).await.map_err(|e| plainly(e, ""))
}

fn total(form: &Value) -> i64 {
    form["invoice"]["prices"].as_array().into_iter().flatten().filter_map(|p| p["amount"].as_i64()).sum()
}

pub async fn pay(me: &Rc<Account>, invoice: Value, agreed: Option<i64>) -> Result<Value, ApiError> {
    let form = form(me, &invoice).await?;
    if let Some(agreed) = agreed.filter(|n| *n != total(&form)) {
        return Err(ApiError::bad(format!("the price is {} now, not {agreed}.", total(&form))));
    }
    let answer = me.call("payments.sendStarsForm", &json!({ "form_id": form["form_id"], "invoice": invoice })).await.map_err(|e| match e.text.ends_with("BALANCE_TOO_LOW") {
        true => ApiError::bad("not enough Telegram Stars on the balance.").like(&e),
        false => plainly(e, ""),
    })?;
    if answer["_"] == "payments.paymentVerificationNeeded" { Ok(json!({ "verification_url": answer["url"] })) } else { Ok(sent(me, &answer)) }
}

pub async fn invoice_of(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    match params.text("invoice_link") {
        Some(link) => Ok(json!({ "_": "inputInvoiceSlug", "slug": last_part(&link).trim_start_matches('$') })),
        None => Ok(json!({ "_": "inputInvoiceMessage", "peer": target(me, params, "chat_id").await?, "msg_id": params.message_id()? })),
    }
}

pub fn shown_form(me: &Account, form: &Value) -> Value {
    let mut out = picked(form, &[("payment_form_id", "form_id#"), ("title", "title"), ("description", "description"), ("photo_url", "photo.url"), ("currency", "invoice.currency"), ("payment_url", "url")]);
    out["total_amount"] = total(form).into();
    out["prices"] = listed(&form["invoice"]["prices"], |p| picked(p, &[("label", "label"), ("amount", "amount")]));
    for (name, there) in [("seller_bot", "bot_id"), ("payment_provider", "provider_id")] {
        if let Some(id) = form[there].as_i64() {
            out[name] = me.peers.borrow().user(id);
        }
    }
    out["type"] = match form["_"].as_str() {
        Some("payments.paymentForm") => "regular",
        _ if form["invoice"]["subscription_period"].is_i64() => "star_subscription",
        _ => "stars",
    }
    .into();
    if form["_"] == "payments.paymentForm" {
        for (name, there) in [("can_save_credentials", "can_save_credentials"), ("needs_password", "password_missing")] {
            out[name] = (form[there] == true).into();
        }
        for (name, there) in [("saved_credentials", &["id", "title"][..]), ("additional_methods", &["url", "title"][..])] {
            out[name] = listed(&form[name], |one| there.iter().map(|n| (n.to_string(), one[*n].clone())).collect());
        }
        if form["native_provider"].is_string() {
            out["native_provider"] = form["native_provider"].clone();
        }
    }
    let invoice = &form["invoice"];
    for (name, there) in [
        ("is_test", "test"), ("needs_name", "name_requested"), ("needs_phone_number", "phone_requested"), ("needs_email", "email_requested"), ("needs_shipping_address", "shipping_address_requested"), ("is_flexible", "flexible"),
        ("sends_phone_number_to_provider", "phone_to_provider"), ("sends_email_to_provider", "email_to_provider"), ("is_recurring", "recurring"),
    ] {
        if invoice[there] == true {
            out[name] = true.into();
        }
    }
    for name in ["max_tip_amount", "suggested_tip_amounts", "terms_url", "subscription_period"] {
        if !invoice[name].is_null() {
            out[name] = invoice[name].clone();
        }
    }
    out
}

pub async fn pay_invoice(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let invoice = invoice_of(me, params).await?;
    let Some(credentials) = params.whole("credentials")? else { return pay(me, invoice, params.int("star_count")).await };
    let form_id = match params.int("payment_form_id") {
        Some(id) => id.into(),
        None => form(me, &invoice).await?["form_id"].take(),
    };
    let data = json!({ "_": "dataJSON", "data": credentials["data"].as_str().map_or_else(|| credentials["data"].to_string(), str::to_string) });
    let given = match credentials["type"].as_str() {
        Some("saved") => {
            let mut wish = json!({ "period": 60 });
            let password = credentials["password"].as_str().map(str::to_string);
            let temporary = signed(me, password, "account.getTmpPassword", &mut wish).await?;
            json!({ "_": "inputPaymentCredentialsSaved", "id": credentials["saved_credentials_id"], "tmp_password": temporary["tmp_password"] })
        }
        Some("apple_pay") => json!({ "_": "inputPaymentCredentialsApplePay", "payment_data": data }),
        Some("google_pay") => json!({ "_": "inputPaymentCredentialsGooglePay", "payment_token": data }),
        _ => json!({ "_": "inputPaymentCredentials", "save": credentials["can_be_saved"] == true || credentials["allow_save"] == true, "data": data }),
    };
    let mut ask = json!({ "form_id": form_id, "invoice": invoice, "credentials": given });
    if let Some(tip) = params.int("tip_amount") {
        ask["tip_amount"] = tip.into();
    }
    let answer = me.call("payments.sendPaymentForm", &ask).await.map_err(|e| plainly(e, ""))?;
    if answer["_"] == "payments.paymentVerificationNeeded" { Ok(json!({ "verification_url": answer["url"] })) } else { Ok(sent(me, &answer)) }
}
