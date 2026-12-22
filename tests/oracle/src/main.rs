// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes cases for the vector test, each with what the Rust crate `bcrypt` gives. One case a line:
//
//   h STRICT COST PASSWORD SALT | RESULT     hashing, with the password and the salt in hex
//   v STRICT PASSWORD HASH | RESULT          checking a password against a hash, given in hex
//   p HASH | RESULT                          reading a hash, given in hex

mod api;
#[path = "../../vector_test/src/run.rs"]
mod run;

use run::hex;
use std::io::Write;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

const ALPHABET: &[u8] = b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut r = Random(0x6263727970742d72);
    let mut hashes: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let lengths: Vec<usize> = (0..=80).chain([100, 255, 1000]).collect();
    // Hashing: every length up to 80 and some longer, with costs 4 to 6, both ways
    for &len in &lengths {
        for strict in [false, true] {
            let cost = 4 + r.below(3) as u32;
            let mut password = r.bytes(len);
            if len > 0 && r.below(4) == 0 {
                let at = r.below(len as u64) as usize;
                password[at] = 0;
            }
            let salt: [u8; 16] = r.bytes(16).try_into().unwrap();
            let result = run::hash(strict, cost, &password, salt);
            writeln!(out, "h {} {} {} {} | {}", strict as u8, cost, hex(&password), hex(&salt), result).unwrap();
            if let Ok(p) = api::hash_with_salt(&password, cost, salt) {
                hashes.push((password, p.format_for_version(api::Version::TwoB).into_bytes()));
            }
        }
    }
    // Costs out of range
    for cost in [0, 1, 3, 32, 33, 99, 100, 4_294_967_295] {
        let salt: [u8; 16] = r.bytes(16).try_into().unwrap();
        writeln!(out, "h 0 {} 61 {} | {}", cost, hex(&salt), run::hash(false, cost, b"a", salt)).unwrap();
    }
    // Checking: the right password, a wrong one, and hashes with one change
    for (password, text) in &hashes {
        for strict in [false, true] {
            writeln!(out, "v {} {} {} | {}", strict as u8, hex(password), hex(text), run::check(strict, password, text))
                .unwrap();
        }
        let mut wrong = password.clone();
        if wrong.is_empty() {
            wrong.push(b'x');
        } else {
            let at = r.below(wrong.len() as u64) as usize;
            wrong[at] ^= 1 << r.below(8);
        }
        writeln!(out, "v 0 {} {} | {}", hex(&wrong), hex(text), run::check(false, &wrong, text)).unwrap();
        for _ in 0..6 {
            let mut changed = text.clone();
            let at = r.below(60) as usize;
            changed[at] = match r.below(4) {
                0 => ALPHABET[r.below(64) as usize],
                1 => b"$+-0123456789 abxy"[r.below(18) as usize],
                2 => 32 + r.below(95) as u8,
                _ => changed[at] ^ 1,
            };
            writeln!(out, "v 0 {} {} | {}", hex(password), hex(&changed), run::check(false, password, &changed)).unwrap();
            writeln!(out, "p {} | {}", hex(&changed), run::parse(&changed)).unwrap();
        }
        // Other lengths, other bytes and other costs
        let mut short = text.clone();
        short.truncate(r.below(60) as usize);
        writeln!(out, "p {} | {}", hex(&short), run::parse(&short)).unwrap();
        let mut long = text.clone();
        long.push(ALPHABET[r.below(64) as usize]);
        writeln!(out, "p {} | {}", hex(&long), run::parse(&long)).unwrap();
        let mut pound = text.clone();
        pound.truncate(58);
        pound.extend_from_slice("£".as_bytes());
        writeln!(out, "p {} | {}", hex(&pound), run::parse(&pound)).unwrap();
        let mut cost = text.clone();
        let c = r.below(100) as u8;
        let plus = r.below(3) == 0;
        cost[4] = if plus { b'+' } else { b'0' + c / 10 };
        cost[5] = b'0' + c % 10;
        writeln!(out, "p {} | {}", hex(&cost), run::parse(&cost)).unwrap();
        // A check hashes with that cost, so only small ones and those that are refused
        let used = if plus { c % 10 } else { c };
        if used <= 9 || used > 31 {
            writeln!(out, "v 0 {} {} | {}", hex(password), hex(&cost), run::check(false, password, &cost)).unwrap();
        }
    }
    // Every last character of the salt and of the hash, of which only some leave the unused bits zero
    let (password, text) = &hashes[0];
    for &c in ALPHABET {
        for at in [28, 59] {
            let mut changed = text.clone();
            changed[at] = c;
            writeln!(out, "p {} | {}", hex(&changed), run::parse(&changed)).unwrap();
            writeln!(out, "v 0 {} {} | {}", hex(password), hex(&changed), run::check(false, password, &changed)).unwrap();
        }
    }
}
