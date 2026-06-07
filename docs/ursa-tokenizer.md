# ursa-tokenizer

BPE (Byte-Pair Encoding) tokenizer designed for source code tokenization, with 58 language-specific special tokens.

## Features

- **Language-aware**: 58 special tokens (one per programming/markup language) let the tokenizer encode language context directly into the token stream
- **BPE-based**: Built on the `tokenizers` crate (HuggingFace ecosystem), compatible with standard BPE training pipelines
- **Training binary**: Ships a `ursa-tokenizer-train-bpe` binary for training custom vocabularies from code corpora

## Usage

```rust
use ursa_tokenizer::{UrsaTokenizer, Language};

let mut tokenizer = UrsaTokenizer::new();
tokenizer.train_from_dir("path/to/corpus/")?;

let tokens = tokenizer.encode("fn main() { println!(\"hello\"); }", Language::Rust);
println!("{:?}", tokens.ids());
```

## CLI

```bash
# Train a new BPE model from a directory of source files
cargo run --bin ursa-tokenizer-train-bpe -- --input ./corpus --output ./vocab.json
```

## Special tokens

The 58 language tokens cover: Rust, Python, JavaScript, TypeScript, Go, Java, C, C++, C#, Ruby, PHP, Swift, Kotlin, Scala, Haskell, Lua, Zig, Nix, SQL, HTML, CSS, YAML, TOML, JSON, Markdown, Shell, Dockerfile, Makefile, and more.

## Dependencies

- `tokenizers` — HuggingFace tokenizers crate (BPE/Vocab)
- `walkdir` — recursive directory traversal for corpus scraping
- `serde` / `serde_json` — vocabulary serialization
- `rand` — random sampling for training
