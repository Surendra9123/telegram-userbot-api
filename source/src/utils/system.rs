// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use std::fs::{DirBuilder, File, Metadata, OpenOptions};
use std::io::Result;
use std::path::Path;
use tokio::net::TcpStream;

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt};

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(not(target_os = "linux"))]
pub use others::*;
#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
pub use windows::*;

pub fn private_folder(path: impl AsRef<Path>) -> Result<()> {
    let mut maker = DirBuilder::new();
    #[cfg(unix)]
    maker.mode(0o700);
    maker.recursive(true).create(path)
}

pub fn new_private_file(path: impl AsRef<Path>) -> Result<File> {
    let mut how = OpenOptions::new();
    #[cfg(unix)]
    how.mode(0o600);
    how.write(true).create_new(true).open(path)
}

pub fn only_mine(path: &Path) {
    #[cfg(unix)]
    let _ = std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o600));
    #[cfg(not(unix))]
    let _ = path;
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::os::fd::AsRawFd;

    fn set(stream: &TcpStream, option: i32, value: i32) {
        unsafe { libc::setsockopt(stream.as_raw_fd(), libc::IPPROTO_TCP, option, &value as *const i32 as *const libc::c_void, 4) };
    }

    pub fn tune(stream: &TcpStream) {
        const THIN_LINEAR_TIMEOUTS: i32 = 16;
        const RTO_MIN_US: i32 = 45;
        for (option, value) in [(libc::TCP_NODELAY, 1), (THIN_LINEAR_TIMEOUTS, 1), (RTO_MIN_US, 50_000)] {
            set(stream, option, value);
        }
    }

    pub fn confirm_soon(stream: &TcpStream) {
        set(stream, libc::TCP_QUICKACK, 1);
    }

    pub fn still_sending(stream: &TcpStream) -> Option<(f64, usize)> {
        let mut info: libc::tcp_info = unsafe { std::mem::zeroed() };
        let mut size = std::mem::size_of::<libc::tcp_info>() as libc::socklen_t;
        let done = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::IPPROTO_TCP, libc::TCP_INFO, &mut info as *mut _ as *mut libc::c_void, &mut size) };
        let mut left: libc::c_int = 0;
        unsafe { libc::ioctl(stream.as_raw_fd(), libc::TIOCOUTQ as _, &mut left) };
        (done == 0 && info.tcpi_unacked > 0).then(|| (info.tcpi_last_ack_recv as f64 / 1000.0, left.max(0) as usize))
    }

    pub fn memory() -> Option<u64> {
        let pages: u64 = std::fs::read_to_string("/proc/self/statm").ok()?.split(' ').nth(1)?.parse().ok()?;
        Some(pages * unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(0) as u64)
    }

    pub fn give_memory_back() {
        #[cfg(target_env = "gnu")]
        unsafe {
            libc::malloc_trim(0)
        };
    }

    pub fn nameless_file() -> Result<File> {
        OpenOptions::new().read(true).write(true).mode(0o600).custom_flags(libc::O_TMPFILE).open(".")
    }
}

#[cfg(not(target_os = "linux"))]
mod others {
    use super::*;

    pub fn tune(stream: &TcpStream) {
        let _ = stream.set_nodelay(true);
    }

    pub fn confirm_soon(_: &TcpStream) {}

    pub fn still_sending(_: &TcpStream) -> Option<(f64, usize)> {
        None
    }

    pub fn memory() -> Option<u64> {
        None
    }

    pub fn give_memory_back() {}

    pub fn nameless_file() -> Result<File> {
        let name = format!("{}.part", crate::utils::secret_name(20));
        let mut how = OpenOptions::new();
        how.read(true).write(true).create_new(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const GONE_AFTER_CLOSE: u32 = 0x0400_0000;
            how.custom_flags(GONE_AFTER_CLOSE).open(name)
        }
        #[cfg(unix)]
        how.mode(0o600).open(&name).and_then(|file| std::fs::remove_file(&name).map(|_| file))
    }
}

#[cfg(unix)]
mod unix {
    use super::*;
    use tokio::signal::unix::{signal, SignalKind};

    pub fn prepare() {
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        unsafe {
            const ARENAS: i32 = -8;
            const TRIM_AFTER: i32 = -1;
            const OWN_PLACE_FROM: i32 = -3;
            libc::mallopt(ARENAS, 2);
            libc::mallopt(TRIM_AFTER, 256 << 10);
            libc::mallopt(OWN_PLACE_FROM, 128 << 10);
        }
        const MOST_FILES: libc::rlim_t = if cfg!(target_os = "macos") { 10240 } else { libc::rlim_t::MAX };
        unsafe {
            libc::umask(0o077);
            let mut files = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            if libc::getrlimit(libc::RLIMIT_NOFILE, &mut files) == 0 {
                files.rlim_cur = files.rlim_max.min(MOST_FILES);
                libc::setrlimit(libc::RLIMIT_NOFILE, &files);
            }
        }
    }

    pub fn running_ns() -> i128 {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
        t.tv_sec as i128 * 1_000_000_000 + t.tv_nsec as i128
    }

    pub fn local_time(at: i64) -> libc::tm {
        let mut t: libc::tm = unsafe { std::mem::zeroed() };
        unsafe { libc::localtime_r(&(at as libc::time_t), &mut t) };
        t
    }

    pub fn free_disk() -> u64 {
        let mut about: libc::statvfs = unsafe { std::mem::zeroed() };
        let done = unsafe { libc::statvfs(c".".as_ptr(), &mut about) };
        if done == 0 { about.f_bavail as u64 * about.f_frsize as u64 } else { u64::MAX }
    }

    pub fn nobody_reads() -> bool {
        let mut out = libc::pollfd { fd: libc::STDOUT_FILENO, events: libc::POLLOUT, revents: 0 };
        unsafe { libc::poll(&mut out, 1, 0) > 0 && out.revents & (libc::POLLERR | libc::POLLHUP) != 0 }
    }

    pub fn echo(on: bool) {
        unsafe {
            let mut how: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(libc::STDIN_FILENO, &mut how) == 0 {
                how.c_lflag = if on { how.c_lflag | libc::ECHO } else { how.c_lflag & !libc::ECHO };
                libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &how);
            }
        }
    }

    pub fn open_to_read(path: &Path) -> Result<File> {
        OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path)
    }

    pub fn stamp(about: &Metadata) -> [i128; 3] {
        let at = |seconds: i64, more: i64| seconds as i128 * 1_000_000_000 + more as i128;
        [about.ino() as i128 ^ (about.dev() as i128) << 64, at(about.mtime(), about.mtime_nsec()), at(about.ctime(), about.ctime_nsec())]
    }

    pub fn read_at(file: &File, out: &mut [u8], from: u64) -> Result<()> {
        file.read_exact_at(out, from)
    }

    pub fn write_at(file: &File, data: &[u8], at: u64) -> Result<()> {
        file.write_all_at(data, at)
    }

    pub fn folder_to_lock() -> Result<File> {
        File::open(".")
    }

    pub async fn told_to_stop(by_hand: bool) -> &'static str {
        let (Ok(mut end), Ok(mut key)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else { return std::future::pending().await };
        tokio::select! {
            _ = end.recv() => "the signal SIGTERM",
            _ = async { while key.recv().await.is_some() && !by_hand {} } => "Ctrl+C",
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::{FileExt, MetadataExt};
    use std::sync::OnceLock;
    use std::time::Instant;
    use tokio::signal::windows::{ctrl_c, ctrl_close};

    const BEFORE_THE_START: i128 = 1_000_000_000_000_000;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(folder: *const u16, free: *mut u64, size: *mut u64, all_free: *mut u64) -> i32;
        fn GetStdHandle(which: u32) -> *mut std::ffi::c_void;
        fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
    }

    pub fn echo(on: bool) {
        const INPUT: u32 = -10i32 as u32;
        const ECHO: u32 = 4;
        unsafe {
            let (handle, mut mode) = (GetStdHandle(INPUT), 0);
            if GetConsoleMode(handle, &mut mode) != 0 {
                SetConsoleMode(handle, if on { mode | ECHO } else { mode & !ECHO });
            }
        }
    }

    pub fn prepare() {
        running_ns();
    }

    pub fn running_ns() -> i128 {
        static START: OnceLock<Instant> = OnceLock::new();
        BEFORE_THE_START + START.get_or_init(Instant::now).elapsed().as_nanos() as i128
    }

    pub fn local_time(at: i64) -> libc::tm {
        let mut t: libc::tm = unsafe { std::mem::zeroed() };
        unsafe { libc::localtime_s(&mut t, &(at as libc::time_t)) };
        t
    }

    pub fn free_disk() -> u64 {
        let here: Vec<u16> = std::ffi::OsStr::new(".").encode_wide().chain([0]).collect();
        let (mut free, mut size, mut all_free) = (0, 0, 0);
        let done = unsafe { GetDiskFreeSpaceExW(here.as_ptr(), &mut free, &mut size, &mut all_free) };
        if done != 0 { free } else { u64::MAX }
    }

    pub fn nobody_reads() -> bool {
        false
    }

    pub fn open_to_read(path: &Path) -> Result<File> {
        File::open(path)
    }

    pub fn stamp(about: &Metadata) -> [i128; 3] {
        const TO_1970: i128 = 116_444_736_000_000_000;
        let at = |ticks: u64| (ticks as i128 - TO_1970) * 100;
        [0, at(about.creation_time()), at(about.last_write_time())]
    }

    pub fn read_at(file: &File, mut out: &mut [u8], mut from: u64) -> Result<()> {
        while !out.is_empty() {
            match file.seek_read(out, from)? {
                0 => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                n => (out, from) = (&mut out[n..], from + n as u64),
            }
        }
        Ok(())
    }

    pub fn write_at(file: &File, mut data: &[u8], mut at: u64) -> Result<()> {
        while !data.is_empty() {
            let n = file.seek_write(data, at)?;
            (data, at) = (&data[n..], at + n as u64);
        }
        Ok(())
    }

    pub fn folder_to_lock() -> Result<File> {
        OpenOptions::new().write(true).create(true).truncate(false).open("userbot_api.lock")
    }

    pub async fn told_to_stop(by_hand: bool) -> &'static str {
        let (Ok(mut key), Ok(mut end)) = (ctrl_c(), ctrl_close()) else { return std::future::pending().await };
        tokio::select! {
            _ = end.recv() => "the closed window",
            _ = async { while key.recv().await.is_some() && !by_hand {} } => "Ctrl+C",
        }
    }
}
