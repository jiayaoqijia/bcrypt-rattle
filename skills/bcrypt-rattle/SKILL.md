---
name: bcrypt-rattle
description: "Use bcrypt-rattle, the password hash bcrypt (the crate bcrypt 0.19.3) with proofs, for Rattle. Use when Rattle code (.rt files) hashes or checks passwords, reads or writes $2b$ hashes, when porting Rust code that uses the `bcrypt` crate, or when a proof has to say what such a hash or check is."
license: GPL-3.0-only
---

# bcrypt-rattle

The password hash bcrypt with the interface of the Rust crate `bcrypt` 0.19.3. Its contracts are proved from a
definition of bcrypt and of the text of a hash, so your proofs can build on them.

Before you use it, know what it doesn't give:

- **It isn't constant-time.** Blowfish reads its S-boxes at places that the password and the salt decide, as in the
  Rust crate. Tell the user if an attacker may share the processor, and nothing is proved about time.
- **The functions with a random salt are only tested.** `hash`, `hash_bytes`, `hash_with_result` and their
  `non_truncating` forms read the salt from Linux and have no contract. Use `hash_with_salt` with a salt from a
  trusted random source where a proof needs a contract.
- **Only 72 bytes of a password count.** The plain functions cut it there, as bcrypt always has. The `non_truncating`
  ones refuse 72 bytes or more.
- This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bcrypt-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bcrypt-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bcrypt_rattle")
   local_path_override(module_name = "bcrypt_rattle", path = "../bcrypt-rattle")
   ```

3. Add `"@bcrypt_rattle//bcrypt"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bcrypt::{hash, hash_with_salt, verify, DEFAULT_COST};

let text = hash(b"hunter2", DEFAULT_COST)?;           // String, "$2b$12$...", 60 bytes, random salt
let ok = verify(b"hunter2", &text)?;                  // bool; the cost and the salt come from the text
let parts = hash_with_salt(b"hunter2", 10, salt)?;    // salt: [u8; 16]; HashParts
let stored = parts.to_string();                       // the text with $2b$; format_for_version for others
```

- Passwords are `&[u8]`, so write `text.as_bytes()` for a `&str`. The crate takes any `AsRef<[u8]>`.
- Errors are `BcryptError`: `CostNotAllowed(cost)` for a cost outside 4 to 31, `InvalidHash(reason)` for text that
  isn't a hash, `Truncation(len)` from the `non_truncating` functions, and `Rand` if Linux gives no random bytes.

## Prove with it

A contract sees a `HashParts` as a record of `cost`, `salt` and `hash`. `Rattle.bcrypt.specs` has the words:

| Word | Meaning |
|:--|:--|
| `bcrypt cost salt key` | The 24 bytes of bcrypt |
| `key_of password` | The password and a zero byte, cut at 72 bytes |
| `hash_result password cost salt strict` | What hashing gives: `Ok (parts cost salt (digest cost salt password))`, or the error |
| `format version p` | The text of a hash, 60 bytes |
| `parse text` | `Some p` if the text is a hash, and `None` if not |
| `check p r` | What `verify` gives for the parts `p` of the hash and `r`, the result of hashing the password with them |
| `is_invalid r` | Whether a result is `InvalidHash` |

| After | The fact is |
|:--|:--|
| `hash_with_salt(pw, cost, salt)` | `result ≡ hash_result pw.now cost salt false` |
| `hash_with_salt_bytes(pw, cost, salt)` | For `p` with `hash_result … ≡ Ok p`, `result ≡ Ok (format TwoB p)` |
| `p.format_for_version(v)` | `result ≡ format v p.now`, and `length result ≡ 60` |
| `HashParts::from_str(s)` | `parse s.now ≡ Some p → result ≡ Ok p`, and `parse s.now ≡ None → is_invalid result ≡ true` |
| `verify(pw, s)` | `parse s.now ≡ Some p → result ≡ check p (hash_result pw.now p.cost p.salt false)`, and `InvalidHash` otherwise |

So a function has a contract such as this one:

```rattle
ghost { from Rattle.bcrypt.specs use check, hash_result, parse };

#[total]
pub fn matches(password: &[u8], stored: &str) -> BcryptResult<bool>
    ensures {
        (p : _) → parse stored.now ≡ Some p
          → result ≡ check p (hash_result password.now p.cost p.salt false)
    }
{
    verify(password, stored)
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the lines
that name it:

```antt
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto)
```

Nothing here gives `parse (format v p) ≡ Some p`. A contract that needs it has to prove it, or say what it does
instead.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
