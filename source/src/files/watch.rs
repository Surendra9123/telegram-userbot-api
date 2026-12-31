// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::ApiError;
use crate::constants::files::PROGRESS_EVERY;
use crate::utils;
use std::cell::Cell;
use std::future::Future;
use tokio::sync::Notify;

type Tell = Box<dyn Fn(u64, u64)>;

#[derive(Default)]
pub struct Watch {
    tell: Option<Tell>,
    done: Cell<u64>,
    total: Cell<u64>,
    told: Cell<(f64, u64)>,
    is_unwanted: Cell<bool>,
    is_stopped: Cell<bool>,
    has_ended: Cell<bool>,
    changed: Notify,
}

impl Watch {
    pub fn telling(tell: impl Fn(u64, u64) + 'static) -> Self {
        Watch { tell: Some(Box::new(tell)), ..Watch::default() }
    }

    pub fn expect(&self, size: u64) {
        self.total.set(self.total.get() + size);
    }

    pub fn add(&self, size: u64) {
        self.done.set(self.done.get() + size);
        let is_due = utils::now() - self.told.get().0 >= PROGRESS_EVERY;
        if is_due || self.done == self.total {
            self.report(self.total.get());
        }
    }

    pub fn finish(&self) {
        if self.told.get().1 != self.done.get() || self.total != self.done {
            self.report(self.done.get());
        }
    }

    fn report(&self, total: u64) {
        self.told.set((utils::now(), self.done.get()));
        if let Some(tell) = &self.tell {
            tell(self.done.get(), total);
        }
    }

    fn stopped(&self, what: &str) -> ApiError {
        self.is_stopped.set(true);
        ApiError::bad(format!("the {what} was cancelled."))
    }

    pub fn check(&self) -> Result<(), ApiError> {
        if self.is_unwanted.get() { Err(self.stopped("upload")) } else { Ok(()) }
    }

    pub async fn unless_stopped<T>(&self, what: &str, work: impl Future<Output = Result<T, ApiError>>) -> Result<T, ApiError> {
        tokio::select! {
            biased;
            _ = self.until(&self.is_unwanted) => Err(self.stopped(what)),
            done = work => done,
        }
    }

    async fn until(&self, is_so: &Cell<bool>) {
        while !is_so.get() {
            self.changed.notified().await;
        }
    }

    fn set(&self, is_so: &Cell<bool>) {
        is_so.set(true);
        self.changed.notify_waiters();
    }

    pub async fn stop(&self) -> bool {
        self.set(&self.is_unwanted);
        self.until(&self.has_ended).await;
        self.is_stopped.get()
    }

    pub fn end(&self) {
        self.set(&self.has_ended);
    }
}
