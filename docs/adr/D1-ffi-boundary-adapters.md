# D1: Isolated FFI Boundary Adapters (`hashid-c` & `hashid-ffi`)

- **Status:** Proposed
- **Date:** 2026-12-26
- **Context:** `hashid` exposes bindings to C, Kotlin, Swift, Python, Ruby, Java, and Node.js while keeping the core `hashid` domain crate 100% pure with `unsafe_code = "forbid"`.

## Decision

Isolate all `unsafe extern "C"` and UniFFI scaffolding inside dedicated `role = "entry"` crates (`crates/hashid-c` and `crates/hashid-ffi`) declaring `ffi_adr = "D1"`, while `crates/hashid` and `crates/hashid-resolve` remain strictly free of `unsafe`.

## Revisit When

- Rust stabilizes safe FFI ABI primitives that eliminate the need for `unsafe extern "C"` in `hashid-c`.

## Trade-offs

| Dimension | Isolated FFI Crates (Chosen) | Feature-Gated FFI Inside Core `hashid` |
| :--- | :--- | :--- |
| Core safety invariant | `crates/hashid` enforces `unsafe_code = "forbid"` unconditionally | Core crate would have to weaken `unsafe_code` when FFI features are enabled |
| Dependency direction | Adapters depend on core; core never sees FFI or UniFFI | Core manifest accumulates foreign-binding dependencies |
