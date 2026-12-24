# rust-code-simplification

[![CI](https://github.com/Innerdialogue/rust-code-simplification/actions/workflows/ci.yml/badge.svg)](https://github.com/Innerdialogue/rust-code-simplification/actions/workflows/ci.yml)

A portable AI agent skill (`SKILL.md`) for making **already-working** Rust code easier to read, understand, and maintain without changing its behaviour. It confirms a green baseline first, then flattens nested control flow, replaces noisy manual loops with readable iterators, and removes redundant clones, allocations, boolean verbosity, and pass-through helpers, one small change at a time, re-running the unmodified existing tests after every edit.

## When to use this skill

Use this skill when working, tested Rust code feels heavier than necessary, including:

- **Deeply nested control flow:** `if`/`match`/`if let` pyramids that can be flattened with `let ... else`, `?`, guard clauses, or clear combinators.
- **Noisy manual loops:** index-driven or mutable-accumulator `while`/`for` loops that read more clearly as short iterator pipelines (`filter`, `map`, `sum`, `collect`, `any`), keeping `for` when that is clearer.
- **Redundant allocations:** needless `.clone()`, `.to_string()`, `.to_owned()`, or throwaway `Vec`/`String` values where borrowing works directly.
- **Boolean verbosity and local clutter:** `if cond { true } else { false }`, `x == true`, dead variables, unreachable branches, and pass-through local helpers.

The skill preserves public signatures, trait/semver bounds, exact error variants and messages, panic behaviour, and ordering, and never edits tests to force a pass. It is not intended for fixing failing tests, panics, or bugs (use `rust-systematic-debugging` first), redesigning module or crate boundaries (use `rust-codebase-architecture`), read-only pull-request review, code that is already clear, hot-path code without benchmark proof, or `unsafe` blocks whose invariants are not fully verified.

## What's inside

| Path | Purpose |
| --- | --- |
| [`SKILL.md`](SKILL.md) | Core agent workflow: scope and baseline gate, Rust-specific simplification passes, one-change-at-a-time loop, and final verification with stop rules |
| [`references/rust-simplification-patterns.md`](references/rust-simplification-patterns.md) | Before/after Rust patterns for control flow, iterators, allocations, boolean verbosity, and local cleanup, plus contract-preservation reminders |
| [`references/readability-vs-cleverness.md`](references/readability-vs-cleverness.md) | Decision rubric for telling genuine clarity wins from code golf |
| [`references/anti-patterns-checklist.md`](references/anti-patterns-checklist.md) | Pre-flight Chesterton's Fence, MSRV, and scope checks, plus during-edit and post-pass checks |
| [`fixtures/verify.sh`](fixtures/verify.sh) | Verification runner for the before/after fixture crates, including test-file parity, Clippy, and rustfmt checks |
| [`fixtures/README.md`](fixtures/README.md) | Individual fixture crates and what each before/after pair illustrates |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Read-only CI (`contents: read`) validating `SKILL.md` frontmatter and running `fixtures/verify.sh` |

## Quick install

Clone or copy this repository as `rust-code-simplification` into your coding agent's skills directory (keeping `SKILL.md`, `references/`, and `fixtures/` together):

```sh
# Generic / shared agents directory
git clone https://github.com/Innerdialogue/rust-code-simplification.git .agents/skills/rust-code-simplification

# Claude Code
git clone https://github.com/Innerdialogue/rust-code-simplification.git .claude/skills/rust-code-simplification

# Cursor
git clone https://github.com/Innerdialogue/rust-code-simplification.git .cursor/skills/rust-code-simplification
```

Or point your agent directly at [`SKILL.md`](SKILL.md) and describe the Rust code to simplify.

## Repository layout

```
rust-code-simplification/
├── SKILL.md                                # the skill instructions
├── references/
│   ├── rust-simplification-patterns.md
│   ├── readability-vs-cleverness.md
│   └── anti-patterns-checklist.md
├── fixtures/                               # before/after Cargo crates
│   ├── README.md
│   ├── verify.sh
│   ├── a-nested-control-flow/              # before/ and after/
│   ├── b-manual-loop-to-iter/              # before/ and after/
│   └── c-redundant-alloc-and-helpers/      # before/ and after/
├── .github/
│   └── workflows/
│       └── ci.yml                          # read-only CI: metadata check + fixtures/verify.sh
├── README.md
├── LICENSE
└── .gitignore
```

## Prerequisites

- Read and write access to the Rust files being simplified, or pasted code for static-only guidance.
- A Rust toolchain with `cargo`, needed to record the baseline, re-run tests after each edit, and run the fixture crates.
- A POSIX shell (`sh`) to run the fixture verification script.
- `git` is optional and only used for `git blame` (Chesterton's Fence checks) and for scoping to a recent diff.

Optional tools:

- `cargo-clippy` (`clippy`), for lint checks (`cargo clippy --all-targets -- -D warnings`).
- `rustfmt` (`cargo fmt`), for formatting checks (`cargo fmt --check`).

The fixtures were tested with `rustc 1.85.1` / `cargo 1.85.1`.

## Running the fixture tests

From the repository root:

```sh
sh fixtures/verify.sh
```

The script gives each crate its own target directory inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, modified, or cleaned, and it removes that temporary root afterwards. It allows zero compiler warnings.

Each `before`/`after` pair shares a `[lib] name` and a `tests/behaviour.rs` integration test. The script first checks, with `cmp`, that the `before` and `after` copies of `tests/behaviour.rs` are byte-for-byte identical for fixtures A, B, and C, so both versions are held to the same unchanged behavioural contract. It then runs `cargo test` on all six crates: A before/after (`nested_guard_before` / `nested_guard_after`, 4 tests each), B before/after (`loop_iter_before` / `loop_iter_after`, 3 tests each), and C before/after (`alloc_cleanup_before` / `alloc_cleanup_after`, 2 tests each). Every crate is expected to pass.

When `cargo clippy` is installed, the script runs `cargo clippy --all-targets -- -D warnings` on the three `after/` crates only. The `before/` crates intentionally contain the verbosity patterns the skill removes, such as `needless_bool` and `redundant_clone`, which Clippy flags. When `cargo fmt` is installed, it runs `cargo fmt --check` on all six crates. If either tool is missing, the script prints `SKIP` for those checks.

Running `cargo` in the fixtures generates `Cargo.lock` files. `verify.sh` records any lockfiles that already existed and removes only newly created ones when it exits or is interrupted. `**/Cargo.lock` is also listed in `.gitignore`.

Individual fixtures are described in [`fixtures/README.md`](fixtures/README.md).

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on pushes and pull requests to `main` with read-only repository permissions (`contents: read`). It checks that `SKILL.md` has valid frontmatter with non-empty `name` and `description` fields, prints the Rust toolchain, Clippy, and rustfmt versions, runs `sh fixtures/verify.sh`, and confirms that no `Cargo.lock` or `target/` directory is left behind. Because `verify.sh` runs the Clippy and `cargo fmt --check` checks itself whenever those tools are installed, they are covered by that same run on runners that have Clippy and rustfmt.

## Tested Hosts

Cross-host assistant testing: **Not yet tested**.

The fixtures were verified locally with `rustc 1.85.1` / `cargo 1.85.1`. `cargo clippy` and `cargo fmt` were not installed locally, so the Clippy and rustfmt checks in `verify.sh` were skipped there. No assistant-level evaluation or A/B benchmark of the skill has been run.

## Attribution

Adapted for Rust from [`skills/code-simplification/SKILL.md`](https://github.com/addyosmani/agent-skills/blob/main/skills/code-simplification/SKILL.md) in [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) (MIT licence). The core principles (behaviour preservation, clarity over cleverness, matching project conventions, staying in scope, never editing tests to force a pass), the Chesterton's Fence step, the one-change-at-a-time loop, the readability-over-cleverness framing, and the anti-pattern and stop-rule structure come from that skill. All Rust guidance, checklists, and Cargo fixtures were written for this repository.

## Licence

[MIT](LICENSE)
