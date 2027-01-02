// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::now;
use std::borrow::Borrow;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

const SPARE: usize = 64;

struct One<V> {
    value: V,
    at: f64,
    turn: u64,
    weight: usize,
}

pub struct Kept<K, V> {
    all: HashMap<K, One<V>>,
    order: VecDeque<(K, u64)>,
    turn: u64,
    weight: usize,
    most: usize,
    seconds: f64,
}

impl<K: Clone + Eq + Hash, V> Default for Kept<K, V> {
    fn default() -> Self {
        Kept::new(0, 0.0)
    }
}

impl<K: Clone + Eq + Hash, V> Kept<K, V> {
    pub fn new(most: usize, seconds: f64) -> Self {
        Kept { all: HashMap::new(), order: VecDeque::new(), turn: 0, weight: 0, most, seconds }
    }

    pub fn limit(&mut self, most: usize, seconds: f64) {
        if (self.most, self.seconds) != (most, seconds) {
            (self.most, self.seconds) = (most, seconds);
            self.tidy();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn get<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.all.get(key).filter(|one| now() - one.at < self.seconds).map(|one| &one.value)
    }

    pub fn get_mut<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.all.get_mut(key).filter(|one| now() - one.at < self.seconds).map(|one| &mut one.value)
    }

    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        self.put_heavy(key, value, 1)
    }

    pub fn put_heavy(&mut self, key: K, value: V, weight: usize) -> Option<V> {
        let (at, turn) = (now(), self.turn + 1);
        self.turn = turn;
        self.weight += weight;
        let old = self.all.insert(key.clone(), One { value, at, turn, weight });
        self.order.push_back((key, turn));
        self.weight -= old.as_ref().map_or(0, |one| one.weight);
        self.trim(at);
        old.filter(|one| at - one.at < self.seconds).map(|one| one.value)
    }

    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let one = self.all.remove(key)?;
        self.weight -= one.weight;
        (now() - one.at < self.seconds).then_some(one.value)
    }

    pub fn forget(&mut self, is_over: impl Fn(&V) -> bool) {
        self.all.retain(|_, one| !is_over(&one.value));
        self.weight = self.all.values().map(|one| one.weight).sum();
    }

    pub fn tidy(&mut self) {
        self.trim(now());
    }

    fn trim(&mut self, now: f64) {
        let over = now - self.seconds;
        while let Some((key, turn)) = self.order.front() {
            let one = self.all.get(key).filter(|one| one.turn == *turn);
            if one.is_some_and(|one| one.at > over) && self.weight <= self.most {
                break;
            }
            let is_there = one.is_some();
            if let Some((key, _)) = self.order.pop_front().filter(|_| is_there) {
                self.remove(&key);
            }
        }
        if self.order.len() > 2 * self.all.len() + SPARE {
            let all = &self.all;
            self.order.retain(|(key, turn)| all.get(key).is_some_and(|one| one.turn == *turn));
        }
        if self.all.capacity() > 4 * self.all.len() + SPARE {
            self.all.shrink_to(2 * self.all.len());
            self.order.shrink_to(2 * self.order.len());
        }
    }
}
