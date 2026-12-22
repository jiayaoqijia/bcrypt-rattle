// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// One case and its result as text. tests/oracle runs the same code over the Rust crate, and vector_test over this
// library, so the two texts are equal when the two give the same results.

use crate::api::{
    hash_with_salt, non_truncating_hash_with_salt, non_truncating_verify, verify, BcryptError, HashParts, Version,
};

pub fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut s = String::new();
    for &b in bytes {
        s.push(digits[(b / 16) as usize] as char);
        s.push(digits[(b % 16) as usize] as char);
    }
    s
}

fn nibble(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

pub fn unhex(text: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    let mut i = 0;
    while i + 1 < text.len() {
        v.push(nibble(text[i]) * 16 + nibble(text[i + 1]));
        i += 2;
    }
    v
}

fn error(e: &BcryptError) -> String {
    match e {
        BcryptError::CostNotAllowed(cost) => format!("CostNotAllowed {}", cost),
        BcryptError::InvalidHash(reason) => format!("InvalidHash {}", reason),
        BcryptError::Truncation(len) => format!("Truncation {}", len),
        _ => String::from("Rand"),
    }
}

fn parts(p: &HashParts) -> String {
    format!(
        "{} {} {} {} {} {} {}",
        p.get_cost(),
        hex(&p.get_salt_raw()),
        p.get_salt(),
        p.format_for_version(Version::TwoA),
        p.format_for_version(Version::TwoB),
        p.format_for_version(Version::TwoX),
        p.format_for_version(Version::TwoY)
    )
}

/// Hashing with a salt
pub fn hash(strict: bool, cost: u32, password: &[u8], salt: [u8; 16]) -> String {
    let r = if strict {
        non_truncating_hash_with_salt(password, cost, salt)
    } else {
        hash_with_salt(password, cost, salt)
    };
    match r {
        Ok(p) => parts(&p),
        Err(e) => error(&e),
    }
}

/// Checking a password
pub fn check(strict: bool, password: &[u8], text: &[u8]) -> String {
    let text = match std::str::from_utf8(text) {
        Ok(text) => text,
        Err(_) => return String::from("not UTF-8"),
    };
    let r = if strict { non_truncating_verify(password, text) } else { verify(password, text) };
    match r {
        Ok(true) => String::from("true"),
        Ok(false) => String::from("false"),
        Err(e) => error(&e),
    }
}

/// Reading a hash
pub fn parse(text: &[u8]) -> String {
    let text = match std::str::from_utf8(text) {
        Ok(text) => text,
        Err(_) => return String::from("not UTF-8"),
    };
    match text.parse::<HashParts>() {
        Ok(p) => parts(&p),
        Err(e) => error(&e),
    }
}
