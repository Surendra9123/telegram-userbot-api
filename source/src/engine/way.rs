// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::{addresses, open_stream, within, Address, Failure};
use crate::util;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::net::TcpStream;
use tokio::sync::Notify;

const CHANGE_AFTER: f64 = 40.0;
const LOOK_LIMIT: f64 = 4.0;
const LONGER: u32 = 5;
const MOST: usize = 500;

thread_local! {
    static WAYS: RefCell<HashMap<[u8; 8], Rc<Way>>> = RefCell::new(HashMap::new());
}

pub struct Way {
    six: Cell<bool>,
    open: [Cell<usize>; 2],
    working: Cell<usize>,
    good_at: Cell<f64>,
    turns: Cell<u32>,
    looking: Cell<bool>,
    pub moved: Notify,
}

pub struct Open {
    way: Rc<Way>,
    six: bool,
    works: Cell<bool>,
}

fn add(cell: &Cell<usize>, up: bool) {
    cell.set(if up { cell.get() + 1 } else { cell.get() - 1 });
}

fn is_six(address: &Address) -> bool {
    address.0.contains(':')
}

fn name(six: bool) -> &'static str {
    if six { "IPv6" } else { "IPv4" }
}

pub fn of(key: [u8; 8], six: bool) -> Rc<Way> {
    WAYS.with_borrow_mut(|ways| {
        if ways.len() > MOST {
            ways.retain(|_, w| Rc::strong_count(w) > 1);
        }
        let new = || Way {
            six: Cell::new(six),
            open: [Cell::new(0), Cell::new(0)],
            working: Cell::new(0),
            good_at: Cell::new(util::now()),
            turns: Cell::new(0),
            looking: Cell::new(false),
            moved: Notify::new(),
        };
        ways.entry(key).or_insert_with(|| Rc::new(new())).clone()
    })
}

impl Way {
    pub fn addresses(&self, dc: i32) -> Vec<Address> {
        addresses(dc).into_iter().filter(|a| is_six(a) == self.six.get()).collect()
    }

    pub fn enter(self: &Rc<Self>, stream: &TcpStream) -> Result<Open, Failure> {
        let six = stream.peer_addr().map_err(|e| Failure::down(e.to_string()))?.is_ipv6();
        if six != self.six.get() || self.open[!six as usize].get() > 0 {
            return Err(Failure::down("this login uses the other network now"));
        }
        add(&self.open[six as usize], true);
        Ok(Open { way: self.clone(), six, works: Cell::new(false) })
    }

    fn stuck(&self) -> bool {
        self.working.get() == 0 && util::now() - self.good_at.get() > CHANGE_AFTER * 2f64.powi(self.turns.get().min(LONGER) as i32)
    }

    pub fn look_elsewhere(self: &Rc<Self>, dc: i32) {
        if !self.stuck() || self.looking.replace(true) {
            return;
        }
        let me = self.clone();
        tokio::task::spawn_local(async move {
            let six = me.six.get();
            let there = match addresses(dc).into_iter().find(|a| is_six(a) != six && a.1 == 443) {
                Some(other) => within(LOOK_LIMIT, open_stream(&other)).await.is_ok(),
                None => false,
            };
            me.looking.set(false);
            if there && me.stuck() {
                crate::warning!("[Telegram] no answer over {}, trying {}", name(six), name(!six));
                me.six.set(!six);
                me.good_at.set(util::now());
                me.turns.set(me.turns.get() + 1);
                me.moved.notify_waiters();
            }
        });
    }
}

impl Open {
    pub fn answered(&self) {
        if !self.works.replace(true) {
            add(&self.way.working, true);
        }
    }

    pub fn moved(&self) -> &Notify {
        &self.way.moved
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        add(&self.way.open[self.six as usize], false);
        if self.works.get() {
            add(&self.way.working, false);
            self.way.good_at.set(util::now());
            self.way.turns.set(0);
        }
    }
}
