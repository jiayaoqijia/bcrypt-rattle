// Copyright 2026 The sm4-rattle Authors
// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Checks published results, and then the cases of the file named on the command line, which tests/oracle wrote with
// what the Rust crate gives. Its first lines say how to read it.

mod published;
mod run;

// The library itself. tests/oracle has a thin layer over the Rust crate with the same names.
mod api {
    pub use bcrypt::{
        hash_with_salt, non_truncating_hash_with_salt, non_truncating_verify, verify, BcryptError, HashParts, Version,
    };
}

// The field at `from`, and where the next one starts
fn field(data: &[u8], from: usize) -> (&[u8], usize) {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    (&data[from..i], i + 1)
}

fn number(text: &[u8]) -> u32 {
    let mut value: u32 = 0;
    for &c in text {
        value = value * 10 + (c - b'0') as u32;
    }
    value
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (wrong, all) = published::check();
    println!("published results: {} of {} right", all - wrong, all);
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    while from < data.len() {
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        let line = &data[from..end];
        let mut bar = 0;
        while line[bar] != b'|' {
            bar += 1;
        }
        let want = &line[bar + 2..];
        let (kind, at) = field(line, 0);
        let got = if kind == b"h" {
            let (strict, at) = field(line, at);
            let (cost, at) = field(line, at);
            let (password, at) = field(line, at);
            let (salt, _) = field(line, at);
            let salt = run::unhex(salt);
            let mut s = [0u8; 16];
            s.copy_from_slice(&salt);
            run::hash(strict == b"1", number(cost), &run::unhex(password), s)
        } else if kind == b"v" {
            let (strict, at) = field(line, at);
            let (password, at) = field(line, at);
            let (text, _) = field(line, at);
            run::check(strict == b"1", &run::unhex(password), &run::unhex(text))
        } else {
            let (text, _) = field(line, at);
            run::parse(&run::unhex(text))
        };
        if got.as_bytes() == want {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                println!("wrong: {}", String::from_utf8_lossy(line));
                println!("  got: {}", got);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed > 0 || wrong > 0 || passed == 0 {
        std::process::exit(1);
    }
}
