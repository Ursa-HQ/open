use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use ursa_tokenizer::{BpeTokenizer, DEFAULT_VOCAB_SIZE};

struct CliArgs {
    corpus_dirs: Vec<PathBuf>,
    output: PathBuf,
    vocab_size: usize,
}

fn main() -> Result<()> {
    let args = parse_args()?;
    let tokenizer = BpeTokenizer::train_from_dirs(&args.corpus_dirs, args.vocab_size)
        .with_context(|| format!("failed to train tokenizer from {} dirs", args.corpus_dirs.len()))?;
    tokenizer.save(&args.output).with_context(|| format!("failed to write {}", args.output.display()))?;
    println!("trained tokenizer: vocab_size={} output={}", tokenizer.vocab_size(), args.output.display());
    Ok(())
}

fn parse_args() -> Result<CliArgs> {
    let mut args = std::env::args().skip(1);
    let mut corpus_dirs = Vec::new();
    let mut output = None;
    let mut vocab_size = DEFAULT_VOCAB_SIZE;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--corpus-dir" => {
                let dir = args.next().map(PathBuf::from).ok_or_else(|| anyhow!("missing value after --corpus-dir"))?;
                corpus_dirs.push(dir);
            },
            "--output" => {
                output = args.next().map(PathBuf::from);
            },
            "--vocab-size" => {
                let value = args.next().ok_or_else(|| anyhow!("missing value after --vocab-size"))?;
                vocab_size = value.parse::<usize>().map_err(|_| anyhow!("invalid vocab size: {value}"))?;
            },
            _ => return Err(anyhow!("unknown argument: {arg}")),
        }
    }

    if corpus_dirs.is_empty() {
        // Default: entire corpus-fast
        corpus_dirs.push(PathBuf::from("/corpus-fast"));
    }
    let output = output.ok_or_else(|| anyhow!("missing --output"))?;

    Ok(CliArgs { corpus_dirs, output, vocab_size })
}
