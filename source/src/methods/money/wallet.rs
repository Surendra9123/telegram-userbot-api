// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::{signin, Account, ApiError};
use crate::constants::methods::PAGE;
use crate::constants::names::PLACE_FIELDS;
use crate::methods::errors::plainly;
use crate::methods::messages::send;
use crate::methods::params::{people, person, target, Params};
use crate::schema::encode::{from_base64, number, truth};
use crate::shapes::crypto::{self, amount, card, changed, copy, gasless, hex, nft, partner, state, text, tidy, transaction};
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

const SIMPLE: [Simple; 17] = [
    simple("getwalletbackupdcs", "wallet.getBackupHolderDcs"),
    simple("gettonconnectsessions", "wallet.tonConnectGetSessions"),
    simple("getcurrencyrates", "payments.getCurrencyRates"),
    Simple { needs: &[("app_client_id", "dapp_client_id"), ("manifest_url", "manifest_url")], ..simple("createtonconnectsession", "wallet.tonConnectCreateSession") },
    Simple { needs: &[("session_id", "session_id"), ("client_id", "client_id")], ..simple("registertonconnectkey", "wallet.tonConnectRegisterKey") },
    Simple { may: &[("session_id", "session_id"), ("app_client_id", "dapp_client_id")], ..simple("gettonconnectrequests", "wallet.tonConnectGetPending") },
    Simple { needs: &[("session_id", "session_id")], ..simple("gettonconnectnexteventid", "wallet.tonConnectNextEventId") },
    Simple { needs: &[("session_id", "session_id")], may: &[("body", "body")], ..simple("closetonconnectsession", "wallet.tonConnectCloseSession") },
    Simple {
        needs: &[("session_id", "session_id"), ("challenge_answer", "challenge_answer"), ("body", "body")],
        may: &[("trace_id", "trace_id")],
        flags: &[("is_error", "error")],
        ..simple("submittonconnectresult", "wallet.tonConnectSubmitConnectResult")
    },
    Simple {
        needs: &[("session_id", "session_id"), ("message_id", "msg_id"), ("request_id", "app_request_id")],
        may: &[("challenge_answer", "challenge_answer")],
        flags: &[("is_declined", "declined")],
        ..simple("claimtonconnectrequest", "wallet.tonConnectClaimRequest")
    },
    Simple {
        needs: &[("session_id", "session_id"), ("message_id", "msg_id"), ("body", "body")],
        may: &[("trace_id", "trace_id")],
        ..simple("submittonconnectresponse", "wallet.tonConnectSubmitResponse")
    },
    Simple { may: &[("crypto_currency", "crypto_currency")], ..simple("getcryptoproviders", "payments.getOnrampProviders") },
    Simple { needs: &[("provider", "provider"), ("crypto_currency", "crypto_currency")], ..simple("getcryptobasecurrencies", "payments.getOnrampBaseCurrencies") },
    Simple {
        needs: &[("provider", "provider"), ("crypto_currency", "crypto_currency")],
        may: &[("base_currency", "base_currency")],
        ..simple("getcryptoavailability", "payments.getOnrampAvailability")
    },
    Simple {
        needs: &[("provider", "provider"), ("crypto_currency", "crypto_currency"), ("base_currency", "base_currency")],
        may: &[("payment_method", "payment_method")],
        ..simple("getcryptolimits", "payments.getOnrampLimits")
    },
    Simple {
        needs: &[("provider", "provider"), ("crypto_currency", "crypto_currency"), ("base_currency", "base_currency")],
        may: &[("base_amount", "base_amount"), ("crypto_amount", "crypto_amount"), ("payment_method", "payment_method")],
        ..simple("getcryptoquote", "payments.getOnrampQuote")
    },
    Simple {
        needs: &[("provider", "provider"), ("crypto_currency", "crypto_currency"), ("address", "address")],
        may: &[
            ("payment_method", "payment_method"),
            ("base_currency", "base_currency"),
            ("base_amount", "base_amount"),
            ("crypto_amount", "crypto_amount"),
            ("memo", "memo"),
            ("theme", "theme"),
            ("success_url", "success_return_url"),
            ("fail_url", "fail_return_url"),
        ],
        ..simple("createcryptopurchase", "payments.createOnrampSession")
    },
];

struct Simple {
    name: &'static str,
    method: &'static str,
    needs: &'static [(&'static str, &'static str)],
    may: &'static [(&'static str, &'static str)],
    flags: &'static [(&'static str, &'static str)],
}

const fn simple(name: &'static str, method: &'static str) -> Simple {
    Simple { name, method, needs: &[], may: &[], flags: &[] }
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let good = text.len() % 2 == 0 && text.bytes().all(|b| b.is_ascii_hexdigit());
    good.then(|| (0..text.len()).step_by(2).filter_map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect())
}

async fn call(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    me.call(method, &ask).await.map_err(|e| plainly(e, ""))
}

async fn password(me: &Rc<Account>, params: &Params, ask: &mut Value) -> Result<(), ApiError> {
    if let Some(password) = params.whole_text("password") {
        let about = me.call("account.getPassword", &json!({})).await?;
        ask["password"] = signin::proof(about, password).await?;
    }
    Ok(())
}

fn key(params: &Params, name: &str) -> Result<Option<Value>, ApiError> {
    let Some(text) = params.text(name) else { return Ok(None) };
    from_hex(&text).map(|k| Some(crate::schema::decode::base64_of(&k).into())).ok_or_else(|| ApiError::bad(format!("{name} must be written in hexadecimal digits.")))
}

fn proof(params: &Params) -> Result<Option<Value>, ApiError> {
    let Some(given) = params.whole("proof")? else { return Ok(None) };
    let time = number(&given["timestamp"]).ok_or_else(|| ApiError::bad("the timestamp of the proof is empty."))?;
    let signature = given["signature"].as_str().filter(|s| from_base64(s).is_some_and(|s| !s.is_empty())).ok_or_else(|| ApiError::bad("the signature of the proof must be base64."))?;
    Ok(Some(json!({ "_": "walletOwnershipProof", "timestamp": time, "signature": signature })))
}

async fn addresses(me: &Rc<Account>, ask: Value) -> Result<Vec<Value>, ApiError> {
    let answer = call(me, "wallet.getUserAddresses", ask).await?;
    let peers = me.peers.borrow();
    let one = |a: &Value| {
        let mut out = json!({ "address": a["address"], "public_key": hex(&a["public_key"]) });
        if let Some(id) = a["user_id"].as_i64() {
            out["user"] = peers.user(id);
        }
        out
    };
    Ok(answer["addresses"].as_array().into_iter().flatten().map(one).collect())
}

async fn transactions(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let list = |name: &str| params.whole(name).map(|v| v.filter(|v| v.as_array().is_some_and(|all| !all.is_empty())));
    let (method, ask) = if let Some(ids) = list("transaction_ids")? {
        ("wallet.getTransactionsByIDs", json!({ "id": ids }))
    } else if let Some(hashes) = list("message_hashes")? {
        ("wallet.getTransactionsByMsgHash", json!({ "msg_hash": hashes }))
    } else {
        let mut ask = json!({ "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(PAGE) });
        match params.text("direction").as_deref() {
            Some("in") => ask["inbound"] = true.into(),
            Some("out") => ask["outbound"] = true.into(),
            None => {}
            _ => return Err(ApiError::bad("direction must be in or out.")),
        }
        ("wallet.getTransactions", ask)
    };
    let answer = call(me, method, ask).await?;
    let peers = me.peers.borrow();
    let all: Vec<Value> = answer["transactions"].as_array().into_iter().flatten().map(|t| transaction(t, &peers)).collect();
    let mut out = json!({ "amount": text(&answer["balance"]), "transactions": all });
    copy(&mut out, &answer, &[("next_offset", "next_offset")]);
    Ok(out)
}

async fn set_card(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let given = params.whole("stickers")?.unwrap_or_else(|| json!([]));
    let real = |v: &Value| v.as_f64().or_else(|| v.as_str()?.parse().ok());
    let one = |s: &Value| {
        let mut place = json!({ "_": "mediaAreaCoordinates" });
        for (name, there) in PLACE_FIELDS {
            match real(&s["position"][name]) {
                Some(n) => place[there] = n.into(),
                None if ["radius", "rotation"].contains(&there) => {}
                None => return Err(ApiError::bad(format!("{name} of a sticker is empty."))),
            }
        }
        if place["rotation"].is_null() {
            place["rotation"] = 0.0.into();
        }
        Ok(json!({ "_": "inputWalletCardSticker", "coordinates": place, "nft_address": s["nft_address"] }))
    };
    let stickers = given.as_array().ok_or_else(|| ApiError::bad("stickers must be a list."))?.iter().map(one).collect::<Result<Vec<_>, _>>()?;
    let mut ask = json!({ "stickers": stickers });
    if let Some(address) = params.text("background_nft_address") {
        ask["bg_nft_address"] = address.into();
    }
    call(me, "wallet.setCardStickers", ask).await.map(|c| card(&c))
}

async fn replace(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    if !params.flag("confirm") {
        return Err(ApiError::bad("this takes the current wallet away from the account; pass confirm to do it."));
    }
    let new = match (key(params, "public_key")?, proof(params)?) {
        (None, None) => json!({ "_": "inputWalletNew" }),
        (Some(key), Some(proof)) => json!({ "_": "inputWalletImported", "public_key": key, "proof": proof }),
        _ => return Err(ApiError::bad("an existing wallet needs both public_key and proof.")),
    };
    let mut ask = json!({ "wallet": new });
    if let Some(anchor) = key(params, "anchor_public_key")? {
        ask["wallet"]["anchor_public_key"] = anchor;
    }
    password(me, params, &mut ask).await?;
    call(me, "wallet.replaceWallet", ask).await.map(|s| state(&s))
}

async fn backup(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let mut ask = json!({});
    if let Some(key) = key(params, "new_public_key")? {
        ask["new_public_key"] = key;
    }
    if let Some(proof) = proof(params)? {
        ask["proof"] = proof;
    }
    if on {
        ask["parts"] = params.whole("parts")?.filter(Value::is_array).ok_or_else(|| ApiError::bad("parts must be a list."))?;
    } else {
        password(me, params, &mut ask).await?;
    }
    call(me, if on { "wallet.enableBackup" } else { "wallet.disableBackup" }, ask).await.map(|s| state(&s))
}

async fn stake(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    let all = params.flag("all");
    let amount = params.int("amount").filter(|n| *n > 0).or(all.then_some(0)).ok_or_else(|| ApiError::bad("amount is empty"))?;
    let mut ask = json!({ "amount": if all { 0 } else { amount } });
    if all {
        ask[if on { "stake_all" } else { "withdraw_all" }] = true.into();
    }
    let answer = call(me, if on { "wallet.stake" } else { "wallet.unstake" }, ask).await?;
    Ok(json!({ "address": answer["destination"], "amount": text(&answer["value"]), "body": answer["body"] }))
}

async fn send_signed(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let signed = |name: &str| match params.text(name) {
        Some(text) if from_base64(&text).is_some_and(|d| !d.is_empty()) => Ok(Some(text)),
        Some(_) => Err(ApiError::bad(format!("{name} must be base64."))),
        None => Ok(None),
    };
    let random_id = utils::random_id();
    let data = signed("data")?.ok_or_else(|| ApiError::bad("data is empty; it must be the transfer signed with the key of the wallet."))?;
    let mut ask = json!({ "data_normal": data, "user_id": person(me, params, "user_id").await?, "random_id": random_id });
    if let Some(data) = signed("data_gasless")? {
        ask["data_gasless"] = data.into();
    }
    let answer = call(me, "wallet.sendTransfer", ask).await?;
    let sent = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateSentWalletTransaction");
    let mut out = json!({});
    if let Some(sent) = sent {
        out = changed("updateSentWalletTransaction", sent, &me.peers.borrow());
        out.as_object_mut().map(|o| o.remove("type"));
    }
    if let Some(message) = send::message_of(me, &answer, random_id) {
        out["message"] = message;
    }
    Ok(out)
}

async fn whose(me: &Rc<Account>, params: &Params) -> Result<i64, ApiError> {
    if params.get("chat_id").is_some() { target(me, params, "chat_id").await } else { Ok(me.id) }
}

async fn balance(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = call(me, "payments.getStarsStatus", json!({ "peer": whose(me, params).await?, "ton": true })).await?;
    Ok(json!({ "currency": "TON", "amount": text(&answer["balance"]["amount"]) }))
}

async fn history(me: &Rc<Account>, params: &Params, ton: bool) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": whose(me, params).await?, "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(PAGE) });
    let flags = [("ton", ton), ("ascending", me.is_bot && !ton), ("inbound", params.text("direction").as_deref() == Some("in")), ("outbound", params.text("direction").as_deref() == Some("out"))];
    for (name, _) in flags.into_iter().filter(|f| f.1) {
        ask[name] = true.into();
    }
    let answer = call(me, "payments.getStarsTransactions", ask).await?;
    let peers = me.peers.borrow();
    let one = |t: &Value| {
        let mut out = json!({ "id": t["id"], "date": t["date"] });
        let is_out = amount(&mut out, &t["amount"], ton);
        let mut other = partner(&t["peer"], &peers);
        if let Some(payload) = t["bot_payload"].as_str().and_then(from_base64) {
            other["invoice_payload"] = String::from_utf8_lossy(&payload).into_owned().into();
        }
        copy(&mut other, t, &[("subscription_period", "subscription_period"), ("withdrawal_date", "transaction_date"), ("withdrawal_url", "transaction_url")]);
        out[if is_out { "receiver" } else { "source" }] = other;
        copy(&mut out, t, &[("title", "title"), ("description", "description")]);
        crypto::flags(&mut out, t, &[("is_refund", "refund"), ("is_pending", "pending"), ("is_failed", "failed"), ("is_gift", "gift")]);
        out
    };
    let mut out = json!({ "transactions": answer["history"].as_array().into_iter().flatten().map(one).collect::<Value>() });
    copy(&mut out, &answer, &[("next_offset", "next_offset")]);
    Ok(out)
}

pub async fn run(me: &Rc<Account>, method: &str, params: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getwallet" => state(&call(me, "wallet.getState", json!({})).await?),
        "createwallet" => create(me, params).await?,
        "getwalletaddresses" => find(me, params).await?,
        "getwallettransactions" => transactions(me, params).await?,
        "getwalletnfts" => nfts(me, params).await?,
        "setwalletcard" => set_card(me, params).await?,
        "sendwallettransfer" => send_signed(me, params).await?,
        "getwalletgaslessinfo" => {
            let a = call(me, "wallet.getGaslessInfo", json!({})).await?;
            gasless(a["updates"].as_array().and_then(|all| all.iter().find(|u| u["_"] == "updateWalletGaslessInfo")).unwrap_or(&a["update"]))
        }
        "getwalletproofchallenge" => tidy(&call(me, "wallet.getProofChallenge", json!({})).await?),
        "replacewallet" => replace(me, params).await?,
        "enablewalletbackup" => backup(me, params, true).await?,
        "disablewalletbackup" => backup(me, params, false).await?,
        "getwalletstakinginfo" => {
            let a = call(me, "wallet.getStakingInfo", json!({})).await?;
            json!({
                "annual_rate": a["apr"], "staked_amount": text(&a["staked"]), "available_amount": text(&a["available"]), "pending_amount": text(&a["pending_ton"]),
                "next_payout_date": a["round_closes_at"], "is_halted": a["halted"] == true, "are_deposits_closed": a["deposits_closed"] == true,
            })
        }
        "stakewallet" => stake(me, params, true).await?,
        "unstakewallet" => stake(me, params, false).await?,
        "getmytonbalance" => balance(me, params).await?,
        "gettontransactions" => history(me, params, true).await?,
        "getstartransactions" => history(me, params, false).await?,
        other => {
            let found = SIMPLE.iter().find(|s| s.name == other);
            match found {
                Some(found) => plain(me, found, params).await?,
                None => return Ok(None),
            }
        }
    }))
}

async fn create(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let who = if params.get("user_id").is_some() { person(me, params, "user_id").await? } else { me.id };
    addresses(me, json!({ "force": true, "id": [who], "addresses": [] })).await?.pop().ok_or_else(|| ApiError::bad("Telegram did not create a wallet."))
}

async fn find(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let ask = match params.whole("addresses")? {
        Some(Value::Array(all)) => json!({ "id": [], "addresses": all }),
        Some(_) => return Err(ApiError::bad("addresses must be a list.")),
        None => json!({ "id": people(me, params).await?, "addresses": [] }),
    };
    addresses(me, ask).await.map(Value::from)
}

async fn nfts(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let answer = call(me, "wallet.getNfts", json!({ "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(PAGE) })).await?;
    let mut out = json!({ "nfts": answer["items"].as_array().into_iter().flatten().map(nft).collect::<Value>() });
    copy(&mut out, &answer, &[("next_offset", "next_offset")]);
    Ok(out)
}

async fn plain(me: &Rc<Account>, about: &Simple, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({});
    for (name, there) in about.needs {
        ask[*there] = params.needed(name)?.into();
    }
    for (name, there) in about.may {
        if let Some(text) = params.text(name) {
            ask[*there] = text.into();
        }
    }
    for (name, there) in about.flags {
        if params.get(name).and_then(truth) == Some(true) {
            ask[*there] = true.into();
        }
    }
    call(me, about.method, ask).await.map(|a| match about.name {
        "gettonconnectsessions" => tidy(&a["sessions"]),
        "getcurrencyrates" => tidy(&a["rates"]),
        _ => tidy(&a),
    })
}
