// Copyright 2026 The bcrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Published results: bcrypt itself on the vectors that the Rust crate's tests take from OpenBSD, and hashes that other
// libraries wrote, as the crate's tests have them.

use bcrypt::{bcrypt, verify};

fn raw(cost: u32, salt: [u8; 16], password: &[u8], want: [u8; 23]) -> bool {
    if cost >= 32 {
        return false;
    }
    let n = password.len();
    if n == 0 {
        return false;
    }
    if n > 72 {
        return false;
    }
    let out = bcrypt(cost, salt, password);
    out[..23] == want[..]
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    let mut all = 0;
    let raws: [(u32, [u8; 16], &[u8], [u8; 23]); 3] = [
        (
            6,
            [0x14, 0x4b, 0x3d, 0x69, 0x1a, 0x7b, 0x4e, 0xcf, 0x39, 0xcf, 0x73, 0x5c, 0x7f, 0xa7, 0xa7, 0x9c],
            b"\0",
            [
                0x55, 0x7e, 0x94, 0xf3, 0x4b, 0xf2, 0x86, 0xe8, 0x71, 0x9a, 0x26, 0xbe, 0x94, 0xac, 0x1e, 0x16, 0xd9, 0x5e,
                0xf9, 0xf8, 0x19, 0xde, 0xe0,
            ],
        ),
        (
            6,
            [0xa3, 0x61, 0x2d, 0x8c, 0x9a, 0x37, 0xda, 0xc2, 0xf9, 0x9d, 0x94, 0xda, 0x03, 0xbd, 0x45, 0x21],
            b"a\0",
            [
                0xe6, 0xd5, 0x38, 0x31, 0xf8, 0x20, 0x60, 0xdc, 0x08, 0xa2, 0xe8, 0x48, 0x9c, 0xe8, 0x50, 0xce, 0x48, 0xfb,
                0xf9, 0x76, 0x97, 0x87, 0x38,
            ],
        ),
        (
            8,
            [0x71, 0x5b, 0x96, 0xca, 0xed, 0x2a, 0xc9, 0x2c, 0x35, 0x4e, 0xd1, 0x6c, 0x1e, 0x19, 0xe3, 0x8a],
            b"abcdefghijklmnopqrstuvwxyz\0",
            [
                0x98, 0xbf, 0x9f, 0xfc, 0x1f, 0x5b, 0xe4, 0x85, 0xf9, 0x59, 0xe8, 0xb1, 0xd5, 0x26, 0x39, 0x2f, 0xbd, 0x4e,
                0xd2, 0xd5, 0x71, 0x9f, 0x50,
            ],
        ),
    ];
    for (cost, salt, password, want) in raws {
        all += 1;
        if !raw(cost, salt, password, want) {
            println!("wrong: bcrypt with cost {}", cost);
            wrong += 1;
        }
    }
    let long = [b'x'; 100];
    let hashes: [(&[u8], &str); 4] = [
        (b"password", "$2a$04$UuTkLRZZ6QofpDOlMz32MuuxEHA43WOemOYHPz6.SjsVsyO1tDU96"),
        (b"correctbatteryhorsestapler", "$2b$04$EGdrhbKUv8Oc9vGiXX0HQOxSg445d458Muh7DAHskb6QbtCvdxcie"),
        (b"correctbatteryhorsestapler", "$2a$04$n4Uy0eSnMfvnESYL.bLwuuj0U/ETSsoTpRT9GVk5bektyVVa5xnIi"),
        (&long, "$2a$05$......................YgIDy4hFBdVlc/6LHnD9mX488r9cLd2"),
    ];
    for (password, hash) in hashes {
        all += 1;
        match verify(password, hash) {
            Ok(true) => {}
            _ => {
                println!("wrong: {}", hash);
                wrong += 1;
            }
        }
    }
    (wrong, all)
}
