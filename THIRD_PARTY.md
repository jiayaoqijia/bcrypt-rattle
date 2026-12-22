# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## sm3-rattle, sm4-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. The layout of this repository, its tests, its
benchmark and its pages follow [sm3-rattle](https://github.com/jiayaoqijia/sm3-rattle),
[sm4-rattle](https://github.com/jiayaoqijia/sm4-rattle) and [sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle),
and these files are adapted from them, with their copyright lines:

| Files | Follow |
|:--|:--|
| `bcrypt/proofs/Bytes.antt`, `bcrypt/specs/Internal.antt`, `put` and `bytes_of` in `bcrypt/src/blowfish.rt` | Writing words into a buffer of bytes, from `sm3/src/hasher.rt` and `sm3/proofs` |
| `tests/vector_test/src/main.rs`, `bench/src/times.rs`, the pages | The test program, the benchmark and the layout of the pages |

## The Rust crate `bcrypt`

By Vincent Prouillet, under the [MIT](licenses/bcrypt/LICENSE) license.

| Files | Follow |
|:--|:--|
| `bcrypt/src/lib.rt`, `bcrypt/src/hash.rt` | The names and signatures of the functions, `HashParts`, `Version` and `BcryptError`, the texts of the errors, and the order in which a hash is checked |
| `tests/vector_test/src/published.rs` | The vectors and the hashes of other libraries in the crate's tests |

## The Rust crate `blowfish`

By the RustCrypto developers, under the [MIT](licenses/blowfish/LICENSE-MIT) or
[Apache-2.0](licenses/blowfish/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `bcrypt/specs/Pi.antt`, `bcrypt/src/pi.rt` | The starting values of P and of the four S-boxes, the digits of π, copied from `src/consts.rs` |

`tests/oracle` and `bench/rust` depend on the crate `bcrypt`, and `cargo` downloads it with `blowfish`. No copy of
either is in this repository.
