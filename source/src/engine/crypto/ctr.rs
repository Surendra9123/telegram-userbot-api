// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use aes::cipher::{Block, BlockCipherEncrypt, KeyInit};
use aes::Aes256;

const TOGETHER: usize = 8;
const SIZE: usize = TOGETHER * 16;

pub struct Ctr {
    cipher: Aes256,
    counter: u128,
    ready: [u8; SIZE],
    used: usize,
}

impl Ctr {
    pub fn new(key: &[u8; 32], start: &[u8; 16]) -> Self {
        Ctr { cipher: Aes256::new(key.into()), counter: u128::from_be_bytes(*start), ready: [0; SIZE], used: SIZE }
    }

    fn renew(&mut self) {
        let mut blocks: [Block<Aes256>; TOGETHER] = std::array::from_fn(|i| self.counter.wrapping_add(i as u128).to_be_bytes().into());
        self.cipher.encrypt_blocks(&mut blocks);
        self.ready.chunks_exact_mut(16).zip(&blocks).for_each(|(to, from)| to.copy_from_slice(from));
        self.counter = self.counter.wrapping_add(TOGETHER as u128);
        self.used = 0;
    }

    pub fn apply(&mut self, mut data: &mut [u8]) {
        while !data.is_empty() {
            if self.used == SIZE {
                self.renew();
            }
            let count = data.len().min(SIZE - self.used);
            let (now, rest) = data.split_at_mut(count);
            now.iter_mut().zip(&self.ready[self.used..]).for_each(|(a, b)| *a ^= b);
            self.used += count;
            data = rest;
        }
    }
}
