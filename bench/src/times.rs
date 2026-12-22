// Copyright 2026 The sm4-rattle Authors
// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times hashing and checking. This file also compiles against the Rust crate `bcrypt`, with which it compares: see
// README.md.

use crate::api::{hash_with_salt, verify, Version};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let micros = best / rounds / 1000;
    println!("{:<34} {:>8} µs", name, micros);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let salt = black_box([0x42u8; 16]);
    let password: &[u8] = black_box(b"correct horse battery staple");
    time!("hash_with_salt, cost 4", 100, {
        black_box(hash_with_salt(password, 4, salt).is_ok());
    });
    time!("hash_with_salt, cost 10", 4, {
        black_box(hash_with_salt(password, 10, salt).is_ok());
    });
    let stored = match hash_with_salt(password, 10, salt) {
        Ok(p) => p.format_for_version(Version::TwoB),
        Err(_) => return,
    };
    time!("verify, cost 10", 4, {
        black_box(verify(password, &stored).is_ok());
    });
}
