// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::part;
use aes::Aes256;
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use ring::digest::{Context, SHA256};

fn hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut work = Context::new(&SHA256);
    parts.iter().for_each(|p| work.update(p));
    part(work.finish().as_ref(), 0)
}

fn msg_key(whole: &[u8; 256], data: &[u8], side: usize) -> [u8; 16] {
    part(&hash(&[&whole[88 + side..120 + side], data]), 8)
}

fn derive(whole: &[u8; 256], msg_key: &[u8; 16], side: usize) -> ([u8; 32], [u8; 32]) {
    let a = hash(&[msg_key, &whole[side..side + 36]]);
    let b = hash(&[&whole[40 + side..76 + side], msg_key]);
    let mix = |a: &[u8], b: &[u8]| part(&[&a[..8], &b[8..24], &a[24..]].concat(), 0);
    (mix(&a, &b), mix(&b, &a))
}

pub fn seal(whole: &[u8; 256], plain: &mut [u8]) -> [u8; 16] {
    let msg_key = msg_key(whole, plain, 0);
    let (key, iv) = derive(whole, &msg_key, 0);
    lock(plain, &key, &iv);
    msg_key
}

pub fn open(whole: &[u8; 256], given: &[u8; 16], data: &mut [u8]) -> bool {
    let (key, iv) = derive(whole, given, 8);
    unlock(data, &key, &iv);
    msg_key(whole, data, 8) == *given
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    hash(&[data])
}

fn number(block: &[u8]) -> u128 {
    u128::from_ne_bytes(part(block, 0))
}

pub fn lock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    assert_eq!(data.len() % 16, 0);
    let work = Aes256::new(key.into());
    let (mut cipher, mut plain) = (number(iv), number(&iv[16..]));
    for block in data.chunks_exact_mut(16) {
        let p = number(block);
        let mut x = (p ^ cipher).to_ne_bytes().into();
        work.encrypt_block(&mut x);
        (cipher, plain) = (number(&x) ^ plain, p);
        block.copy_from_slice(&cipher.to_ne_bytes());
    }
}

pub fn unlock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    assert_eq!(data.len() % 16, 0);
    let work = Aes256::new(key.into());
    let (mut cipher, mut plain) = (number(iv), number(&iv[16..]));
    for block in data.chunks_exact_mut(16) {
        let c = number(block);
        let mut x = (c ^ plain).to_ne_bytes().into();
        work.decrypt_block(&mut x);
        (plain, cipher) = (number(&x) ^ cipher, c);
        block.copy_from_slice(&plain.to_ne_bytes());
    }
}
