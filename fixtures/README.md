# Fixtures

Minimal, zero-dependency Cargo crate pairs illustrating the Rust simplification passes covered by `rust-code-simplification`.

Every crate has a distinct `[package] name`, while each `before`/`after` pair shares a `[lib] name` so both crates compile and run against a **byte-for-byte identical** `tests/behaviour.rs` integration test suite.

| Fixture | Before Package | After Package | Simplification Illustrated |
|---|---|---|---|
| `a-nested-control-flow` | `nested_guard_before` | `nested_guard_after` | Flattening a 6-level `if let`/`if`/`match` pyramid into linear `let ... else`, `?`, `rsplit_once`, and guard clauses while preserving exact `ParseError` variants and `Display` strings. |
| `b-manual-loop-to-iter` | `loop_iter_before` | `loop_iter_after` | Replacing manual `while`-index accumulator loops with readable `iter().filter().map().collect()`, `.sum()`, and `.any()` pipelines without code golf. |
| `c-redundant-alloc-and-helpers` | `alloc_cleanup_before` | `alloc_cleanup_after` | Removing redundant `.clone()`, `.to_string()`, intermediate `Vec<String>` allocations, boolean verbosity (`== true`, `== false`, `if matched { true } else { false }`), and a pass-through `trim_wrapper` helper. |

## Verification

Run the portable verification script (POSIX `sh` + `cargo` only):

```sh
sh fixtures/verify.sh
```

`verify.sh`:
- Assigns each crate its own `CARGO_TARGET_DIR` inside a private `mktemp -d` root so an inherited `CARGO_TARGET_DIR` is never used, modified, or cleaned.
- Records any pre-existing `Cargo.lock` files before running Cargo and removes **only** newly generated `Cargo.lock` files on exit/interrupt/termination via `trap`.
- Verifies byte-for-byte parity between `before/tests/behaviour.rs` and `after/tests/behaviour.rs` for every pair.
- Runs `cargo test` on every crate with zero compiler warnings allowed.
- Runs `cargo clippy --all-targets -- -D warnings` on all `after/` crates (`SKIP` if `cargo clippy` is not installed; `before/` intentionally contains verbosity patterns that clippy flags).
- Runs `cargo fmt --check` on every crate (`SKIP` if `cargo fmt` is not installed).
