# Contributing to ursahq-open

Thanks for your interest! This repo is MIT-licensed and open to contributions.

## Code of conduct

Be respectful, constructive, and inclusive. This is a small ecosystem — good faith goes a long way.

## What we accept

- Bug fixes
- Documentation improvements
- New icon components for `lucide-dioxus`
- New reusable components for `dioxus-components`
- Better exchange trait definitions

## What we don't accept

- Anything that adds external service dependencies or API keys
- Breaking semver without discussion
- Non-MIT-compatible code

## Setup

```bash
git clone https://github.com/UrsaHQ/ursahq-open
cd ursahq-open
cargo check --workspace
```

## Before submitting

1. Run `cargo test --workspace` — all tests must pass
2. Run `cargo clippy --workspace` — no new warnings
3. Run `cargo fmt` — consistent formatting
4. Update docs if you change public API surface

## PR process

1. Open an issue to discuss non-trivial changes first
2. Submit a PR against `main`
3. CI runs on GitHub Actions (cargo test + clippy)
4. Maintainer reviews within a week
