# ursahq-open — Public Rust Crates

MIT-licensed Rust crates from the UrsaHQ ecosystem, available for anyone to use, fork, or learn from.

## Workspace

The repo is a Cargo workspace with 4 crates:

| Crate | Description | Use case |
|-------|-------------|----------|
| [ursa-tokenizer](./ursa-tokenizer.md) | BPE tokenizer with 58 language-specific special tokens for source code | Tokenize training data for code models |
| [dioxus-components](./dioxus-components.md) | Reusable Dioxus 0.7 UI components — Button, Card, Modal, DataTable, Navbar | Production Dioxus apps |
| [exchange-trait](./exchange-trait.md) | Exchange abstraction protocol — trait definitions for order management, price feeds, position tracking | Multi-exchange trading systems |
| [lucide-dioxus](./lucide-dioxus.md) | Lucide SVG icon components for Dioxus 0.7 (✨ training corpus for Ursa Seed model) | Dioxus apps that need icons, ML training data |

## Quick start

```bash
# Check everything compiles
cargo check --workspace

# Run tests
cargo test --workspace

# Lint
cargo clippy --workspace
```

## Using a crate

Add individual crates as git dependencies in your `Cargo.toml`:

```toml
[dependencies]
exchange-trait = { git = "https://github.com/UrsaHQ/ursahq-open", package = "exchange-trait" }
```

Or clone the repo and use path dependencies for local development.

## License

MIT — see [LICENSE](../LICENSE).

Semver respected for all published crates.

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).
