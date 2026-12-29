// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod gifts;
pub mod payments;
pub mod stars;
pub mod wallet;

use crate::accounts::{Account, ApiError};
use crate::methods::params::Params;
use crate::methods::table::{self, done, listed, sent, words, Row};
use crate::shapes::gift::gift;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getstarsubscriptions", "payments.getStarsSubscriptions", "?missing_balance:flag peer==\"me\" ?offset:text=\"\"", stars::subscriptions),
    Row("editstarsubscription", "payments.changeStarsSubscription", "peer==\"me\" subscription_id:text is_canceled>canceled:flag", done),
    Row("reusestarsubscription", "payments.fulfillStarsSubscription", "peer==\"me\" subscription_id:text", done),
    Row("edituserstarsubscription", "payments.botCancelStarsSubscription", "user_id:user telegram_payment_charge_id>charge_id:text is_canceled>restore:not", done),
    Row("getgiftcodeinfo", "payments.checkGiftCode", "code>slug:slug", stars::code),
    Row("applygiftcode", "payments.applyGiftCode", "code>slug:slug", done),
    Row("getavailablegifts", "payments.getStarGifts", "hash==0", |me, a| json!({ "gifts": listed(&a["gifts"], |g| gift(&me.peers.borrow(), g)) })),
    Row("cansendgift", "payments.checkCanSendGift", "gift_id:int", can_send),
    Row("convertgifttostars", "payments.convertStarGift", "owned_gift_id>stargift:gift", done),
    Row("deletegift", "payments.deleteStarGift", "owned_gift_id>stargift:gift", done),
    Row("deletebusinessaccountgift", "payments.deleteStarGift", "owned_gift_id>stargift:gift", done),
    Row("showgift", "payments.saveStarGift", "owned_gift_id>stargift:gift unsave==false", done),
    Row("hidegift", "payments.saveStarGift", "owned_gift_id>stargift:gift unsave==true", done),
    Row("setgiftresaleprice", "payments.updateStarGiftPrice", "owned_gift_id>stargift:gift ?price>resell_amount:price={\"_\":\"starsAmount\",\"amount\":0,\"nanos\":0}", done),
    Row("setpinnedgifts", "payments.toggleStarGiftsPinnedToTop", "?chat_id>peer:chat=\"me\" owned_gift_ids>stargift:gifts", done),
    Row("setchatgiftnotifications", "payments.toggleChatStarGiftNotifications", "chat_id>peer:chat ?is_enabled>enabled:flag=true", done),
    Row("craftgift", "payments.craftStarGift", "owned_gift_ids>stargift:gifts", sent),
    Row("answergiftpurchaseoffer", "payments.resolveStarGiftOffer", "message_id>offer_msg_id:int accept>decline:not", sent),
    Row("sendgiftpurchaseoffer", "payments.sendStarGiftOffer", "chat_id>peer:chat gift_name>slug:slug price:price duration:int random_id==\"random\" ?paid_message_star_count>allow_paid_stars:int", sent),
    Row("getgiftcollections", "payments.getStarGiftCollections", "?chat_id>peer:chat=\"me\" hash==0", |me, a| listed(&a["collections"], |c| gifts::collection(me, c))),
    Row("creategiftcollection", "payments.createStarGiftCollection", "?chat_id>peer:chat=\"me\" name>title:text ?owned_gift_ids>stargift:gifts=[]", gifts::collection),
    Row("editgiftcollection", "payments.updateStarGiftCollection", "?chat_id>peer:chat=\"me\" collection_id:int ?name>title:text ?added_gift_ids>add_stargift:gifts ?removed_gift_ids>delete_stargift:gifts ?owned_gift_ids>order:gifts", gifts::collection),
    Row("deletegiftcollection", "payments.deleteStarGiftCollection", "?chat_id>peer:chat=\"me\" collection_id:int", done),
    Row("setgiftcollectionorder", "payments.reorderStarGiftCollections", "?chat_id>peer:chat=\"me\" collection_ids>order:ints", done),
    Row("getgiftupgradepreview", "payments.getStarGiftUpgradePreview", "gift_id:int", gifts::preview),
    Row("getgiftupgradevariants", "payments.getStarGiftUpgradeAttributes", "gift_id:int", gifts::variants),
    Row("getuniquegift", "payments.getUniqueStarGift", "gift_name>slug:slug", |me, a| gift(&me.peers.borrow(), &a["gift"])),
    Row("getuniquegiftvalue", "payments.getUniqueStarGiftValueInfo", "gift_name>slug:slug", gifts::value),
    Row("getgiftsforcrafting", "payments.getCraftStarGifts", "gift_id:int ?offset:text=\"\" ?limit:int=100", gifts::mine),
    Row("getactivegiftauctions", "payments.getStarGiftActiveAuctions", "hash==0", |me, a| listed(&a["auctions"], |one| gifts::auction(me, one))),
    Row("getgiftauctionacquiredgifts", "payments.getStarGiftAuctionAcquiredGifts", "gift_id:int", |me, a| listed(&a["gifts"], |g| gifts::acquired(me, g))),
];

fn can_send(me: &Rc<Account>, answer: &Value) -> Value {
    if answer["_"] == "payments.checkCanSendGiftResultOk" {
        return json!({ "can_send": true });
    }
    let mut out = json!({ "can_send": false });
    out["reason"] = words(&answer["reason"], &me.peers.borrow())["text"].take();
    out
}

fn told(params: &Params, answer: Value) -> Value {
    if answer["message_id"].is_i64() && !params.flag("return_message") { true.into() } else { answer }
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getmystarbalance" => stars::stars(me).await?,
        _ => {
            let mut found = table::run(me, ROWS, method, p).await?;
            if found.is_none() {
                found = gifts::run(me, method, p).await?;
            }
            if found.is_none() {
                found = wallet::run(me, method, p).await?;
            }
            return Ok(found.map(|answer| told(p, answer)));
        }
    }))
}
