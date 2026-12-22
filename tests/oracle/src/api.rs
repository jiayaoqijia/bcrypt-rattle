// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, with the interface of this library: passwords as byte slices.

pub use bcrypt::{BcryptError, HashParts, Version};

pub fn hash_with_salt(password: &[u8], cost: u32, salt: [u8; 16]) -> bcrypt::BcryptResult<HashParts> {
    bcrypt::hash_with_salt(password, cost, salt)
}

pub fn non_truncating_hash_with_salt(password: &[u8], cost: u32, salt: [u8; 16]) -> bcrypt::BcryptResult<HashParts> {
    bcrypt::non_truncating_hash_with_salt(password, cost, salt)
}

pub fn verify(password: &[u8], hash: &str) -> bcrypt::BcryptResult<bool> {
    bcrypt::verify(password, hash)
}

pub fn non_truncating_verify(password: &[u8], hash: &str) -> bcrypt::BcryptResult<bool> {
    bcrypt::non_truncating_verify(password, hash)
}
