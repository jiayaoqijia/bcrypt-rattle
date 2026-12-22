# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**The time of a call depends on the password and the salt.** Blowfish reads its S-boxes at places that they decide, as
in the Rust crate. A program that shares a processor or its caches with an attacker may leak something of a password
this way. `verify` compares all 23 bytes of a hash whatever the first difference, but nothing here is proved about time.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/bcrypt-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the password, the hash or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or a hash that bcrypt doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The time of a call, and the entries of the S-boxes that it reads, depend on the password and the salt.
- Passwords and the state of Blowfish stay in memory. Nothing overwrites them.
- bcrypt uses only the first 72 bytes of a password, and the functions without `non_truncating` in their name ignore
  the rest, as in the Rust crate and in OpenBSD.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists one advisory for the Rust crate `bcrypt`, RUSTSEC-2026-0199: `verify` panicked on
a hash that wasn't ASCII, in 0.19.0 and 0.19.1. This port follows 0.19.3, which fixed it, and its `verify` is proved
never to panic (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
