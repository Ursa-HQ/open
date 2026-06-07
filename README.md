# ursahq-open

Public Rust crates from the UrsaHQ ecosystem. MIT licensed.

## Crates

| Crate | Description | Docs |
|-------|-------------|------|
| [ursa-tokenizer](crates/ursa-tokenizer/) | BPE tokenizer with 58 language-specific special tokens for source code | [docs](docs/ursa-tokenizer.md) |
| [dioxus-components](crates/dioxus-components/) | Reusable Dioxus 0.7 UI components — Button, Card, Modal, DataTable, Navbar, and more | [docs](docs/dioxus-components.md) |
| [exchange-trait](crates/exchange-trait/) | Exchange abstraction protocol — trait definitions for order management, price feeds, and position tracking | [docs](docs/exchange-trait.md) |
| [lucide-dioxus](crates/lucide-dioxus/) | Lucide SVG icon components for Dioxus 0.7 (training corpus) | [docs](docs/lucide-dioxus.md) |

## Build

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace
```

## Documentation

See the [docs/](docs/) directory for crate-level documentation and contributing guides.

## License

MIT — see [LICENSE](LICENSE).
