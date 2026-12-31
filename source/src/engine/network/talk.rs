// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::framing::next;
use super::{Line, Network};
use crate::constants::network::{ADDRESSES_AT_ONCE, LONGEST_TALK, PROBE_LIMIT, ROOM, TALK_HEAD};
use crate::engine::clock::first_id;
use crate::engine::{i32_at, no_entry, u32_at, within, Failure};
use crate::utils;
use std::rc::Rc;
use grammers_tl_types as tl;
use tl::{Deserializable, Serializable};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub struct Talk {
    line: Line,
    got: Vec<u8>,
}

impl Talk {
    pub async fn open(net: &Rc<Network>, road: usize, dc: i32) -> Result<Self, Failure> {
        let (line, _) = net.connect(road, dc, false, ADDRESSES_AT_ONCE, PROBE_LIMIT).await?;
        Ok(Talk { line, got: Vec::new() })
    }

    async fn packet(&mut self) -> Result<Vec<u8>, Failure> {
        let mut data = vec![0; 4096];
        loop {
            if let Some((start, end, whole)) = next(self.line.unwrap.frame, &self.got)? {
                let packet = self.got[start..end].to_vec();
                self.got.drain(..whole);
                return Ok(packet);
            }
            let n = self.line.stream.read(&mut data).await.map_err(|e| Failure::down(e.to_string()))?;
            if n == 0 || self.got.len() > LONGEST_TALK {
                return Err(Failure::down("the connection was closed"));
            }
            self.line.unwrap.take(&mut data[..n], &mut self.got)?;
        }
    }

    pub async fn ask<T: Deserializable>(&mut self, query: &impl Serializable) -> Result<T, Failure> {
        let body = query.to_bytes();
        let mut packet = [&[0; ROOM + 8][..], &first_id().to_le_bytes(), &(body.len() as u32).to_le_bytes(), &body].concat();
        let mut out = std::mem::take(&mut self.line.start);
        out.extend_from_slice(&self.line.wrap.wrap(&mut packet, ROOM));
        self.line.stream.write_all(&out).await.map_err(|e| Failure::down(e.to_string()))?;
        let answer = self.packet().await?;
        if answer.len() < TALK_HEAD + 4 {
            return Err(no_entry(i32_at(&answer, 0).unwrap_or(0)));
        }
        let size = u32_at(&answer, 16).unwrap_or(0) as usize;
        let body = answer.get(TALK_HEAD..TALK_HEAD + size).ok_or_else(|| Failure::down("damaged packet"))?;
        T::from_bytes(body).map_err(|e| Failure::down(format!("unreadable login answer ({e})")))
    }
}

pub async fn meet(net: &Rc<Network>, road: usize, dc: i32, nonce: [u8; 16], end: f64) -> Result<(Talk, tl::types::ResPq), Failure> {
    let mut talk = within(end - utils::now(), Talk::open(net, road, dc)).await?;
    let answer = within(end - utils::now(), talk.ask(&tl::functions::ReqPqMulti { nonce })).await;
    let tl::enums::ResPq::Pq(offer) = answer.map_err(|e| net.unanswered(road, e))?;
    Ok((talk, offer))
}

pub async fn probe(net: &Rc<Network>, road: usize, dc: i32) -> Result<f64, Failure> {
    let began = utils::now();
    let nonce = utils::random();
    let (_, offer) = meet(net, road, dc, nonce, began + PROBE_LIMIT).await?;
    if offer.nonce == nonce { Ok(utils::now() - began) } else { Err(Failure::down("the answer belongs to another login")) }
}
