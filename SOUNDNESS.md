# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`bcrypt` computes bcrypt as Provos and Mazières define it**, as
[`bcrypt/specs/Blowfish.antt`](bcrypt/specs/Blowfish.antt) writes it down: Blowfish, its state from the digits of π, the
expensive key schedule EksBlowfishSetup with 2^cost rounds, and the text "OrpheanBeholderScryDoubt" encrypted 64 times.
This holds for every cost below 32, every salt and every key of 1 to 72 bytes.

**Hashing, reading and checking do what [`bcrypt/specs/Hash.antt`](bcrypt/specs/Hash.antt) says**, for every input:

- `hash_with_salt` and `non_truncating_hash_with_salt` refuse a cost outside 4 to 31 with `CostNotAllowed`, and the
  second refuses a password of 72 bytes or more with `Truncation` and its length plus one. Otherwise they give the cost,
  the salt and the first 23 bytes of bcrypt, with the password and a zero byte after it, cut at 72 bytes, as the key.
- `hash_with_salt_bytes` and `non_truncating_hash_with_salt_bytes` give the 60 bytes of that hash as text.
- `format_for_version` writes `$`, the version, `$`, the cost in two digits, `$`, and the salt and the hash in the
  radix-64 code of bcrypt, with the alphabet `./A-Za-z0-9`. The text has 60 bytes. `get_salt` gives the salt in that
  code.
- `from_str` reads a hash: 60 ASCII characters, with `$` at 0, 3 and 6, a version `2a`, `2b`, `2x` or `2y`, a cost of
  two digits, or `+` and a digit, as Rust reads a number, and a salt and a hash that decode to 16 and 23 bytes with the
  unused bits zero. It gives these parts if the text is one, and `InvalidHash` if it isn't.
- `verify` and `non_truncating_verify` read the hash, hash the password with its cost and salt, and give whether the 23
  bytes are the same. If the text isn't a hash, they give `InvalidHash`, and errors of hashing they pass on.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the password? | Yes. Blowfish reads its S-boxes at places that the password and the salt decide, as in the Rust crate. `verify` reads all 23 bytes whatever the first difference, but nothing is proved about time |
| `hash`, `non_truncating_hash`, `hash_bytes`, `non_truncating_hash_bytes`, `hash_with_result`, `non_truncating_hash_with_result` | Tested only. They take a random salt from Linux, and so have no contract. The salt is then hashed by the proved functions |
| Does the definition give the published results? | Tested only: the vector test checks the three vectors of OpenBSD in the Rust crate's tests, and four hashes from other libraries. No proof computes them |
| Is the table of π right? | Tested only, through those results. It is copied from the Rust crate `blowfish` |
| What do the texts of errors say, and `{}` and `{:?}`? | Tested to be the same as in the Rust crate. The contract of `from_str` says only that the error is `InvalidHash` |
| Does the password stay in memory? | Yes, it may. Nothing is overwritten |
| Is bcrypt hard to break? | Nothing. The proofs are about the definition, not about attacks |
| Does it behave as the Rust crate does? | 3,769 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** If they copied bcrypt or the format of the crate wrongly, the code would compute something else,
  and the proofs would hold. Against that, the vector test compares the code with the Rust crate, with OpenBSD's
  vectors and with hashes from Python, Node and an online tool.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them. The random salt also rests on
  Linux's `getrandom`.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
