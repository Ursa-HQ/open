# ursahq-open

Public Rust crates from the UrsaHQ ecosystem. MIT licensed.

## Crates

| Crate | Description |
|-------|-------------|
| [ursa-tokenizer](crates/ursa-tokenizer/) | BPE tokenizer with 58 language-specific special tokens for source code |
| [dioxus-components](crates/dioxus-components/) | Reusable Dioxus 0.7 UI components — Button, Card, Modal, DataTable, Navbar, and more |
| [exchange-trait](crates/exchange-trait/) | Exchange abstraction protocol — trait definitions for order management, price feeds, and position tracking |

## Build

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace
```

## License

MIT — see [LICENSE](LICENSE).
