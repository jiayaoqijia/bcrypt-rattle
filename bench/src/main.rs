// Copyright 2026 The sm4-rattle Authors
// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

// The library itself. bench/rust has a thin layer over the Rust crate with the same names.
mod api {
    pub use bcrypt::{hash_with_salt, verify, Version};
}

fn main() {
    times::all();
}
