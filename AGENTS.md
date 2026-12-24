# rust-code-simplification: agent instructions

## Purpose

This repository packages the `rust-code-simplification` agent skill: it makes already-working Rust code easier to read and maintain without changing its behaviour, confirming a green baseline first and then simplifying one small change at a time while re-running the unmodified existing tests after every edit.

## Repository layout

```
rust-code-simplification/
├── SKILL.md                  # the skill instructions (YAML frontmatter + workflow)
├── README.md                 # usage, install, prerequisites, fixture commands, attribution
├── AGENTS.md                 # this file
├── llms.txt                  # machine-readable index of the skill and reference files
├── references/               # supporting guides loaded by SKILL.md
│   ├── rust-simplification-patterns.md
│   ├── readability-vs-cleverness.md
│   └── anti-patterns-checklist.md
├── fixtures/                 # before/after Cargo crates
│   ├── README.md             # what each fixture models
│   ├── verify.sh             # verification runner
│   ├── a-nested-control-flow/      # before/ and after/
│   ├── b-manual-loop-to-iter/      # before/ and after/
│   └── c-redundant-alloc-and-helpers/ # before/ and after/
├── .github/workflows/ci.yml  # read-only CI: SKILL.md frontmatter check + fixtures/verify.sh
├── LICENSE                   # MIT licence
└── .gitignore
```

## Verifying changes

```sh
sh fixtures/verify.sh
```

The script gives every Cargo invocation its own isolated temporary `CARGO_TARGET_DIR` inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, and removes that temporary directory afterwards. Cargo may generate `Cargo.lock` files; the script removes only the lockfiles newly created by the run and leaves pre-existing ones alone. Do not commit `target/` or `Cargo.lock`. Some fixtures are designed to fail, and the script passes only when those expected failures happen exactly as designed (see [`fixtures/README.md`](fixtures/README.md)).

## Rules for agents editing this repository

- Keep the `SKILL.md` YAML frontmatter valid: `name` must stay `rust-code-simplification` (matching the folder and repository), and `description` must stay non-empty and trigger-focused (when an agent should use the skill).
- Preserve expected-fail versus expected-pass fixture semantics:
  - All six `before`/`after` crates are expected to pass `cargo test`, and each pair's `tests/behaviour.rs` must stay byte-for-byte identical (`cmp` parity).
  - The `before/` crates intentionally keep the verbosity patterns the skill removes, so Clippy (`-D warnings`) runs only on the three `after/` crates.
- Do not weaken `fixtures/verify.sh` checks to make a run pass; fix the cause instead.
- Keep CI read-only: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) must keep `permissions: contents: read`, with no deploy steps or secrets.
- Preserve the licence and attribution notices in `LICENSE` and the README Attribution section.
- Use `Innerdialogue` / `innerdialogue` only for the owner or author; never add personal names, emails, or private URLs.
