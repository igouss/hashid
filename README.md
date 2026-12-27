# hashid

Content-addressed, human-typeable short IDs for Rust.

```text
br-8cda
myproj-survey-the-users-3f9k1
br-8cda.1.2
```

Short enough to retype from a terminal. Stable enough to put in a commit
message. Unique enough to key a database on.

A UUID is unique and unusable: nobody retypes `f47ac10b-58cc-4372-a567-0e02b2c3d479`
into a terminal, and it tells you nothing about what it names. A counter is
typeable but needs a central allocator, which is exactly what you do not have
when two branches, two laptops, or two agents are minting concurrently. `hashid`
sits between them: IDs are derived from the content they name, so they need no
coordination; they are three to eight base36 characters, so a human can retype
one; and they carry your namespace, so you can tell at a glance what one is.

## Quick start

```rust
use std::collections::HashSet;
use hashid::{Id, Minter, Request};

let mut known: HashSet<String> = HashSet::new();
let minter = Minter::new("myproj").expect("a usable prefix");

let request = Request::from_nanos("Ship the thing", 1_783_686_896_789_012_345)
    .with_creator("iouri")
    .with_population(known.len());

// You bring the store. The crate asks it one question and never opens it.
let id = minter
    .mint(&request, |id: &Id| Ok(known.contains(&id.to_string())))
    .expect("minting succeeds");

assert!(id.to_string().starts_with("myproj-"));
known.insert(id.to_string());
```

`hashid` ships no store and no port trait: the lookup is a plain fallible
closure. Answering *is this ID taken?* is the whole integration — one indexed
lookup, and against a real database it is one line over a method you already
have.

Everything derivable from `parse_id` is deliberately absent. `Id` carries
`prefix`, `hash` and `child_path`, so an ID's depth, its root-ness, its parent
and its n-th child are each one expression in your own code.

See [`crates/hashid/README.md`](crates/hashid/README.md) for full crate
documentation.

## What an ID is

```text
br - survey-the-users - 3f9k1 . 2
^^   ^^^^^^^^^^^^^^^^   ^^^^^   ^
│    │                  │       └─ child path (optional, hierarchical)
│    │                  └───────── base36 hash, adaptively sized
│    └──────────────────────────── slug (optional, human-readable)
└───────────────────────────────── prefix (your namespace)
```

The hash is **content-addressed**: your title, description, creator, and
creation timestamp are length-prefixed, SHA-256'd, and rendered in base36.
Identical content at an identical instant yields an identical ID.

Its **length adapts** to how many IDs you already have, via a birthday bound: a
young dataset gets three characters, a dataset of a million has silently widened
to eight. You never pick a length.

Uniqueness is **not left to the hash**. Every candidate is checked against your
store, and on collision the minter escalates — more nonces, then a longer
hash, then a wider fallback. If it genuinely runs out it returns an error; it
will not hand back an ID it knows is taken.

## Repository layout

```text
crates/hashid   the Rust domain library: no I/O, no unsafe, three deps.
spec/           the language-independent format specification.
```

## The specification

[`spec/hashid-spec.md`](spec/hashid-spec.md) specifies the format completely and
independently of any implementation: the grammar, the seed encoding byte by
byte, the digest, the adaptive length, the escalation ladder, and the error
taxonomy.

## Verifying

```console
$ cargo clippy --workspace --all-targets -- -D warnings
$ cargo test --workspace
```

## License

MIT OR Apache-2.0
