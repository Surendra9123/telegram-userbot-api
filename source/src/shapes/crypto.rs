// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::{chat_id_of, CHANNEL_BASE, Peers};
use crate::schema::encode::from_base64;
use crate::shapes;
use serde_json::{json, Map, Value};

const LONG: [&str; 12] = ["id", "session_id", "event_id", "msg_id", "amount", "balance", "fee", "value", "staked", "available", "pending_ton", "min_amount"];
pub const PLACE: [(&str, &str); 6] =
    [("x_percentage", "x"), ("y_percentage", "y"), ("width_percentage", "w"), ("height_percentage", "h"), ("rotation_angle", "rotation"), ("corner_radius_percentage", "radius")];

pub fn text(value: &Value) -> Value {
    if value.is_number() { value.to_string().into() } else { value.clone() }
}

pub fn copy(out: &mut Value, from: &Value, names: &[(&str, &str)]) {
    for (name, there) in names {
        if !from[*there].is_null() {
            out[*name] = from[*there].clone();
        }
    }
}

fn copy_texts(out: &mut Value, from: &Value, names: &[(&str, &str)]) {
    for (name, there) in names {
        if !from[*there].is_null() {
            out[*name] = text(&from[*there]);
        }
    }
}

pub fn flags(out: &mut Value, from: &Value, names: &[(&str, &str)]) {
    for (name, there) in names {
        if from[*there] == true {
            out[*name] = true.into();
        }
    }
}

pub fn hex(bytes: &Value) -> Value {
    let data = bytes.as_str().and_then(from_base64).unwrap_or_default();
    data.iter().map(|b| format!("{b:02x}")).collect::<String>().into()
}

pub fn tidy(value: &Value) -> Value {
    match value {
        Value::Object(all) if all.get("_").is_some_and(|n| n == "dataJSON") => all["data"].clone(),
        Value::Object(all) if all.get("_").and_then(Value::as_str).is_some_and(|n| n.starts_with("webDocument")) => all["url"].clone(),
        Value::Object(all) => {
            let one = |(name, inside): (&String, &Value)| {
                let shown = match name.as_str() {
                    "_" => return None,
                    long if LONG.contains(&long) => text(inside),
                    _ => tidy(inside),
                };
                let name = match name.as_str() {
                    "dapp_client_id" => "app_client_id",
                    "msg_id" => "message_id",
                    "expires" | "expires_date" => "expiration_date",
                    other => other,
                };
                Some((name.to_string(), shown))
            };
            all.iter().filter_map(one).collect::<Map<_, _>>().into()
        }
        Value::Array(all) => all.iter().map(tidy).collect(),
        other => other.clone(),
    }
}

pub fn state(state: &Value) -> Value {
    if state["_"] == "walletStateEmpty" {
        return json!({ "exists": false, "is_creating": state["creating"] == true });
    }
    json!({
        "exists": true, "address": state["address"], "public_key": hex(&state["public_key"]), "amount": text(&state["balance"]),
        "has_backup": state["backup_enabled"] == true, "can_enable_backup": state["can_enable_backup"] == true, "can_export_phrase": state["can_export_phrase"] == true,
    })
}

pub fn nft(item: &Value) -> Value {
    let mut out = json!({ "address": item["address"], "owner_address": item["owner_address"], "index": item["index"] });
    copy(&mut out, item, &[("collection_address", "collection_address")]);
    for name in ["name", "description"] {
        out[name] = item[name].as_str().unwrap_or("").into();
    }
    for (name, there) in [("image_url", "image"), ("small_image_url", "image_small"), ("content_url", "content_url"), ("animation_url", "lottie")] {
        copy(&mut out, &item[there], &[(name, "url")]);
    }
    if item["attributes"].is_array() {
        out["attributes"] = item["attributes"].as_array().into_iter().flatten().map(|a| json!({ "trait_type": a["trait_type"], "value": a["value"] })).collect();
    }
    if item["gift"].is_object() {
        out["gift"] = json!({ "base_name": item["gift"]["title"], "name": item["gift"]["slug"], "number": item["gift"]["num"] });
    }
    out
}

pub fn card(card: &Value) -> Value {
    let sticker = |s: &Value| {
        let mut place = json!({});
        copy(&mut place, &s["coordinates"], &PLACE);
        if place["corner_radius_percentage"].is_null() {
            place["corner_radius_percentage"] = 0.0.into();
        }
        json!({ "position": place, "nft": nft(&s["nft"]) })
    };
    let mut out = json!({ "address": card["address"], "amount": text(&card["balance"]), "stickers": card["stickers"].as_array().into_iter().flatten().map(sticker).collect::<Value>() });
    copy(&mut out, &card["bg_nft_item"], &[("background_nft_address", "address")]);
    out
}

pub fn of_user(wallet: &Value) -> Value {
    let mut out = json!({ "address": wallet["address"], "amount": text(&wallet["balance"]) });
    if wallet["public_key"].is_string() {
        out["public_key"] = hex(&wallet["public_key"]);
    }
    copy(&mut out, wallet, &[("state_init", "state_init")]);
    out
}

pub fn transaction(about: &Value, peers: &Peers) -> Value {
    let peer = &about["peer"];
    let name = peer["_"].as_str().and_then(|n| n.strip_prefix("walletTransactionPeer")).unwrap_or("");
    let kind = match name {
        "User" => "user",
        "Channel" => "channel",
        "Address" => "address",
        "Onramp" => "purchase",
        "TelegramGift" => "gift",
        "OnchainGift" => "gift_trade",
        "Staking" => "staking",
        _ => "other",
    };
    let mut partner = json!({ "type": kind });
    copy(&mut partner, peer, &[("address", "address"), ("domain", "domain"), ("provider_name", "provider_name")]);
    if let Some(id) = peer["user_id"].as_i64() {
        partner["user"] = peers.user(id);
    }
    if let Some(id) = peer["channel_id"].as_i64() {
        partner["chat"] = peers.chat(-CHANNEL_BASE - id);
    }
    if peer["action"].is_object() {
        partner["action"] = tidy(&peer["action"]);
        let action = peer["action"]["_"].as_str().unwrap_or("").trim_start_matches("walletOnchainGiftAction").trim_start_matches("walletStakingAction");
        partner["action"]["type"] = action.chars().fold(String::new(), |out, c| if c.is_ascii_uppercase() && !out.is_empty() { out + "_" } else { out } + &c.to_ascii_lowercase().to_string()).into();
    }
    let mut out = json!({ "id": about["id"], "date": about["date"], "amount": text(&about["amount"]), "fee": text(&about["fee"]), "is_incoming": about["incoming"] == true, "partner": partner });
    flags(&mut out, about, &[("is_gasless", "gasless"), ("is_failed", "failed"), ("is_key_change", "key_change"), ("is_comment_encrypted", "comment_encrypted"), ("is_suspected_spam", "suspected_spam")]);
    copy(&mut out, about, &[("comment", "comment"), ("hash", "tx_hash")]);
    if about["nft"].is_object() {
        out["nft"] = nft(&about["nft"]);
    }
    out
}

pub fn gasless(about: &Value) -> Value {
    json!({
        "is_available": about["available"] == true, "left_count": about["left"], "reset_date": about["reset_at"],
        "min_amount": text(&about["min_amount"]), "relayer_address": about["relayer_address"],
    })
}

pub fn changed(name: &str, update: &Value, peers: &Peers) -> Value {
    match name {
        "updateWalletState" => json!({ "type": "state", "state": state(&update["state"]) }),
        "updateSentWalletTransaction" => {
            let mut out = json!({ "type": "transaction", "message_hash": update["msg_hash"] });
            flags(&mut out, update, &[("is_gasless", "gasless")]);
            if update["transaction"].is_object() {
                out["transaction"] = transaction(&update["transaction"], peers);
            }
            out
        }
        "updateWalletGaslessInfo" => json!({ "type": "gasless_info", "gasless_info": gasless(update) }),
        "updateWalletTonConnectSession" => json!({ "type": "ton_connect_session", "session": tidy(&update["session"]) }),
        _ => json!({ "type": "ton_connect_closed", "session_ids": update["session_ids"].as_array().into_iter().flatten().map(text).collect::<Value>() }),
    }
}

pub fn transfer(action: &Value) -> Value {
    let mut out = json!({ "transaction_id": action["transaction_id"], "peer_address": action["peer_address"], "amount": text(&action["amount"]) });
    copy(&mut out, action, &[("comment", "comment"), ("provider_name", "onramp_provider_name")]);
    flags(&mut out, action, &[("is_comment_encrypted", "comment_encrypted")]);
    out
}

pub fn request(action: &Value) -> Value {
    let state = if action["accepted"] == true { "accepted" } else if action["declined"] == true { "declined" } else { "pending" };
    let mut out = json!({ "session_id": text(&action["session_id"]), "expiration_date": action["expires"], "state": state });
    copy(&mut out, action, &[("topic", "topic"), ("trace_id", "trace_id"), ("app_name", "dapp_name")]);
    out
}

pub fn given_in_crypto(action: &Value) -> Value {
    let mut out = json!({ "currency": action["currency"], "amount": action["amount"] });
    copy(&mut out, action, &[("star_count", "stars"), ("cryptocurrency", "crypto_currency"), ("transaction_id", "transaction_id")]);
    copy_texts(&mut out, action, &[("cryptocurrency_amount", "crypto_amount")]);
    out
}

pub fn partner(peer: &Value, peers: &Peers) -> Value {
    let kind = match peer["_"].as_str().and_then(|n| n.strip_prefix("starsTransactionPeer")) {
        Some("") => {
            let id = chat_id_of(&peer["peer"]).unwrap_or(0);
            let mut out = json!({ "type": if id > 0 { "user" } else { "chat" } });
            shapes::who(&mut out, id, peers, ["user", "chat"]);
            return out;
        }
        Some("Fragment") => "fragment",
        Some("Ads") => "telegram_ads",
        Some("API") => "telegram_api",
        Some("AppStore") => "app_store",
        Some("PlayMarket") => "play_market",
        Some("PremiumBot") => "premium_bot",
        _ => "other",
    };
    json!({ "type": kind })
}

pub fn amount(out: &mut Value, amount: &Value, ton: bool) -> bool {
    let (whole, small) = (amount["amount"].as_i64().unwrap_or(0), amount["nanos"].as_i64().unwrap_or(0));
    out["amount"] = if ton { whole.unsigned_abs().to_string().into() } else { whole.unsigned_abs().into() };
    if small != 0 {
        out["nanostar_amount"] = small.unsigned_abs().into();
    }
    whole < 0 || small < 0
}
