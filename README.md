<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bcrypt-rattle</h1>

<p align="center">
  <strong>The password hash bcrypt, proved equal to its definition</strong>
  <br />
  The Rust crate <a href="https://github.com/Keats/rust-bcrypt"><code>bcrypt</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bcrypt%200.19.3-3%2C769%20cases-blue" alt="tested against bcrypt 0.19.3: 3,769 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-no-red" alt="constant time: no" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Keats/rust-bcrypt"><img src="https://img.shields.io/badge/port%20of-bcrypt-dea584?logo=rust&amp;logoColor=white" alt="port of: bcrypt" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **The time of a call depends on the password and the salt.** Blowfish reads its S-boxes at places that they decide,
> as in the Rust crate. A program that shares a processor or its caches with an attacker may leak something of a
> password. Nothing here is proved about time.

> [!IMPORTANT]
> **What is only tested, and not proved:** the functions that take a random salt (`hash` and the others without
> `with_salt` in their name), that the definition gives the published results, the texts of the errors, and the time.
> The random salt comes from Linux, and the proved functions hash it.

bcrypt is the password hash of Niels Provos and David Mazières, from OpenBSD in 1999. It makes a hash slow on purpose,
with a cost that doubles the work for each step, and keeps the cost and the salt in the text of the hash, so that a
check needs nothing else. This library has the interface of the Rust crate: hash a password, store the text, and check
a password against it later.

```rust
use bcrypt::{hash_with_salt, verify};

let salt = [0x26, 0x71, 0xd4, 0x8d, 0x6c, 0xd5, 0xc3, 0xa6, 0xc9, 0x26, 0x14, 0x0d, 0x2f, 0x28, 0x68, 0x12];
let parts = hash_with_salt(b"My S3cre7 P@55w0rd!", 5, salt).unwrap();
let stored = parts.to_string();
assert!(stored == "$2b$05$HlFShUxTu4ZHHfOLJwfmCeDj/kuKFKboanXtDJXxCC7aIPTUgxNDe");

assert!(verify(b"My S3cre7 P@55w0rd!", &stored).unwrap());
assert!(!verify(b"my s3cre7 p@55w0rd!", &stored).unwrap());
```

| Claim | Basis |
|:--|:--|
| `bcrypt` is EksBlowfishSetup and 64 encryptions of "OrpheanBeholderScryDoubt", as Provos and Mazières define them, for every cost, salt and key | **Proved** |
| Hashing checks the cost and the length as the Rust crate does, and hashes the password with a zero byte after it, cut at 72 bytes | **Proved** |
| A hash is written as `$2b$`, the cost, and the salt and the hash in the radix-64 code of bcrypt, 60 bytes in all | **Proved** |
| Reading a hash takes exactly the texts that the definition takes, and gives `InvalidHash` for every other | **Proved** |
| `verify` gives whether the password gives the same 23 bytes, with the cost and the salt of the hash | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| Hashing with a random salt | **Tested**, not proved |
| It gives the same results as the Rust crate, in 3,769 cases, and the published results | **Tested** |
| It is as fast as the Rust crate | **Measured**, on one machine: about 13 % less time than Rust at costs 4 and 10 |
| The time of a call doesn't depend on the password | **No**, see above |

**Related work.** OpenBSD's `bcrypt.c` and libxcrypt have bcrypt in C, tested and not proved. This one has the
interface of the Rust crate, and proofs that its hashes are those of the definition. The pages and the tests follow
[sm3-rattle](https://github.com/jiayaoqijia/sm3-rattle), by the same author.

## Features

- **The interface of `bcrypt` 0.19.3**: `hash`, `verify`, `hash_with_salt`, `HashParts` with `format_for_version`,
  `get_salt` and `from_str`, the `non_truncating` forms, the forms that give 60 bytes, `Version` and `BcryptError`.
- **Proved from a short definition** of Blowfish, the key schedule and the format of a hash, in two files.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/bcrypt-rattle.git
cd bcrypt-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/bcrypt.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/bcrypt.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about three minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bcrypt_rattle")
local_path_override(module_name = "bcrypt_rattle", path = "../bcrypt-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bcrypt_rattle//bcrypt",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on two
definitions. [`bcrypt/specs/Blowfish.antt`](bcrypt/specs/Blowfish.antt) is the cipher and bcrypt itself, on numbers and
lists, in about a hundred lines, with its state from [`Pi.antt`](bcrypt/specs/Pi.antt).
[`bcrypt/specs/Hash.antt`](bcrypt/specs/Hash.antt) is the text of a hash and what hashing and checking give. These are
the main parts:

```
-- One round of Blowfish, on the halves L and R
round state i (l ∷ r ∷ []) = [ bit_xor (f state (bit_xor l (at state i))) r, bit_xor l (at state i) ]

-- EksBlowfishSetup: the salted schedule once, then 2^cost rounds of the key and the salt
setup cost salt key = repeat (2 ^ cost) (λ state. expand (expand state key no_salt) salt no_salt)
                        (expand pi key (stream_word salt))

-- The key is the password with a zero byte after it, cut at 72 bytes, and a hash keeps 23 bytes
key_of password = take 72 (password ++ [ 0 ])
digest cost salt password = take 23 (bcrypt cost salt (key_of password))

-- What a hash looks like
format version p =
  36 ∷ version_text version ++ [ 36, 48 + p.cost / 10 % 10, 48 + p.cost % 10, 36 ] ++ encode p.salt ++ encode p.hash
```

```mermaid
flowchart LR
    src["<b>bcrypt/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bcrypt/specs</b><br/>bcrypt as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bcrypt/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a `HashParts` as its cost, its salt and its 23 bytes of hash.

| Function | Promise |
|:--|:--|
| `bcrypt` | The 24 bytes are `bcrypt cost salt password`, for a cost below 32 and 1 to 72 bytes of key |
| `hash_with_salt` | `CostNotAllowed` unless the cost is 4 to 31, and otherwise the parts of the hash of the password |
| `non_truncating_hash_with_salt` | The same, but `Truncation` for a password of 72 bytes or more |
| `hash_with_salt_bytes` and its `non_truncating` form | The 60 bytes of the text of that hash, with `$2b$` |
| `get_cost`, `get_salt_raw`, `get_salt` | The cost, the salt, and the salt in the radix-64 code |
| `format_for_version` | `format version parts`, which has 60 bytes |
| `from_str` | The parts, if `parse` takes the text, and `InvalidHash` if it doesn't |
| `verify`, `non_truncating_verify` | For a hash, whether the password gives the same 23 bytes with its cost and salt, or the error of hashing; for any other text, `InvalidHash` |

So a text that `hash_with_salt_bytes` wrote, read back by `verify` with the same password, gives `true`, and the
[example](example/src/main.rt) has both contracts.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Blowfish.antt`](bcrypt/specs/Blowfish.antt) with the paper of Provos and Mazières and with OpenBSD,
  and [`Hash.antt`](bcrypt/specs/Hash.antt) with the Rust crate. No proof computes a published result from the
  definition. The vector test checks them on the code.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time, and the time does depend on the secrets.** Each round of Blowfish reads four
entries of the S-boxes, at places that the password and the salt decide. Nothing overwrites the password or the state
when a call ends. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 642 | 379 | 1,087 |

The largest parts are on the radix-64 code, a loop that reads four characters at a time and a tail of two or three,
and on reading a hash, where each of the three parts can fail.

## Design

```mermaid
flowchart LR
    pw["password"] --> key["<b>key</b><br/>the password and a zero byte,<br/>cut at 72 bytes"]
    key --> eks["<b>EksBlowfishSetup</b><br/>2^cost rounds of the<br/>key and the salt"]
    salt["salt<br/>16 bytes"] --> eks
    eks --> enc["<b>64 encryptions</b><br/>of OrpheanBeholderScryDoubt"]
    enc --> fmt["<b>text</b><br/>$2b$, the cost,<br/>salt and 23 bytes in radix-64"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class key,eks,enc step
    class fmt done
```

The state of Blowfish is one array of 1,042 words: P1 to P18 and then the four S-boxes, as the definition has it. An
encryption makes its 16 rounds two at a time, so that the halves never change places. The key schedule writes the
state over from the front, two words at a time, and so does the code. Reading a hash first checks its shape, then
decodes the cost, the salt and the hash, and only then hashes the password.

## API

| Part | Available |
|:--|:--|
| Functions | `hash`, `non_truncating_hash`, `hash_bytes`, `non_truncating_hash_bytes`, `hash_with_result`, `non_truncating_hash_with_result`, `hash_with_salt`, `non_truncating_hash_with_salt`, `hash_with_salt_bytes`, `non_truncating_hash_with_salt_bytes`, `verify`, `non_truncating_verify`, `bcrypt` |
| `HashParts` | `get_cost`, `get_salt`, `get_salt_raw`, `format_for_version`, `Display`, `Debug`, `FromStr`, `Clone` |
| `Version` | `TwoA`, `TwoX`, `TwoY`, `TwoB`, with `Display` and `Debug` |
| `BcryptError` | `CostNotAllowed`, `InvalidHash`, `Rand`, `Truncation`, with `Display` and `Debug` |
| Constants | `DEFAULT_COST`, 12 |

### What is missing

- `write_for_version` into any `fmt::Write`, and the `format` that gives 60 bytes. `format_for_version` and the `_bytes`
  functions do the same.
- `PartialEq` and `Eq` on `HashParts`, and `std::error::Error` on `BcryptError`.
- The features `zeroize` and `alloc`. Nothing is overwritten.

### What differs

- Passwords are `&[u8]`. In the crate they are any `AsRef<[u8]>`, so a `&str` needs `.as_bytes()` here.
- `bcrypt` takes the key as it is, and its contract asks for 1 to 72 bytes and a cost below 32. The crate panics
  otherwise.
- The random salt is read with Linux's `getrandom` call, and not through the crate `getrandom`.

## Use it with an AI model

[`skills/bcrypt-rattle`](skills/bcrypt-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bcrypt-rattle
/plugin install bcrypt-rattle@bcrypt-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bcrypt-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that changes a stored password only if the old one checks, and prove that the new text is the hash
> of the new password.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bcrypt/src`](bcrypt/src) | The code, with its contracts |
| [`bcrypt/specs`](bcrypt/specs) | bcrypt and the text of a hash as definitions, and the table of π |
| [`bcrypt/proofs`](bcrypt/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 3,769 cases, and compares each with what the Rust crate 0.19.3 gives, as text. They
hash passwords of every length up to 80 bytes and some longer, some with zero bytes in them, with costs 4 to 6, both
ways, and costs out of range. They check the right password, a wrong one, and hashes with one character changed, cut
short, made longer, with a character that isn't ASCII, with other costs, and with each last character of the salt and
of the hash, of which only some leave the unused bits zero.

The same program checks the three vectors of OpenBSD that the Rust crate's tests have, and four hashes from Python,
Node, an online tool, and Python with a password of 100 bytes. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eighteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a proof that fails over a value, or a goal that stays open, not only a name that went missing:

- F reads the second byte of the S-boxes from bit 17
- F reads S-box 3 one place off
- the key stream starts one byte late
- the key schedule mixes in the salt first
- the key schedule makes one round too few
- the magic text is encrypted 63 times
- Blowfish doesn't swap the halves at the end
- the first two output words are swapped
- the key loses its zero byte
- cost 31 is refused
- the strict functions refuse 71 bytes
- `verify` compares 22 bytes
- the salt is read from character 8
- the cost may start with a minus
- the radix-64 code drops a bit of the second character
- decoding lets the unused bits through
- the cost is written as its last digit twice
- `2x` is written as `2y`

</details>

## Benchmarks

The lower the better. `Rust` is `bcrypt` 0.19.3, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `hash_with_salt`, cost 4 | 1.19 ms | 1.36 ms | 1.36 ms |
| `hash_with_salt`, cost 10 | 72.7 ms | 83.2 ms | 83.3 ms |
| `verify`, cost 10 | 72.9 ms | 83.2 ms | 83.2 ms |

Nearly all the time goes to the key schedule of Blowfish, which cost 10 runs 1,024 times. A faster bcrypt helps an
attacker as much as a server, so pick the cost by the time that you can afford, not by the library.

These are the best of 9 runs, three times, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which cost should I use?

The Rust crate suggests 12, and OWASP says 10 at least. Pick the highest that your server can afford for each login.

### Why are only 72 bytes of a password used?

The key schedule of Blowfish takes at most 72 bytes, and bcrypt has always cut a password there. Hash a longer secret
first, or use the `non_truncating` functions, which refuse it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet. Its time also depends
on the password.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bcrypt` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bcrypt:bcrypt.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/bcrypt-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bcrypt-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`bcrypt`](https://github.com/Keats/rust-bcrypt) by Vincent Prouillet, under the MIT license, and
the table of π comes from [`blowfish`](https://github.com/RustCrypto/block-ciphers/tree/master/blowfish) by the
RustCrypto developers, under the MIT or Apache-2.0 license, as you choose. None of them has a part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
