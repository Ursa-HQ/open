# AGENTS.md — ursahq-open

**This repo is:** Public Rust crates — ursa-tokenizer, dioxus-components, exchange-trait.
**This repo is NOT:** Any private code, product logic, trading strategies, infrastructure configs.

This is the only public repo. Everything committed here is MIT-licensed and
safe for external consumption. Never commit internal paths, secrets, or
ursahq-specific logic here.

## Sister repos (private)

| Repo | Path | How it uses us |
|------|------|----------------|
| ursahq-sites | /mnt/fast/ursahq-sites | path dep on dioxus-components |
| ursahq-trading | /mnt/fast/ursahq-trading | path dep on exchange-trait |
| ursahq-ml | /mnt/fast/ursahq-ml | path dep on ursa-tokenizer |

## Structure

```
ursahq-open/
├── Cargo.toml               ← workspace: all 3 crates
├── rust-toolchain.toml
├── rustfmt.toml
├── LICENSE                  ← MIT
├── README.md
├── .github/workflows/ci.yml ← cargo test, cargo clippy
└── crates/
    ├── ursa-tokenizer/      ← BPE tokenizer, 58 special tokens
    ├── dioxus-components/   ← Reusable Dioxus 0.7 UI components
    └── exchange-trait/      ← Exchange abstraction protocol
```

## Build / Test

- `cargo check --workspace`
- `cargo test --workspace`
- `cargo clippy --workspace`
- CI runs on vanilla GitHub Actions — no internal services

## Guardrails

- NEVER commit private code, secrets, or internal paths here
- All crates: `license = "MIT"`, `publish = true`
- Semver required for published crates
- Issues and PRs stay on GitHub — wiki curator does NOT ingest them
- This repo has NO knowledge of any sister repo
