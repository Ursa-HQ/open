use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use rand::Rng;
use tempfile;
use tokenizers::{
    models::{
        bpe::{BpeTrainer, BPE},
        TrainerWrapper,
    },
    pre_tokenizers::byte_level::ByteLevel,
    tokenizer::{AddedToken, EncodeInput, Tokenizer},
};
use walkdir::WalkDir;

pub const SPECIAL_TOKEN_PAD: u32 = 0;
pub const SPECIAL_TOKEN_BOS: u32 = 1;
pub const SPECIAL_TOKEN_EOS: u32 = 2;
pub const SPECIAL_TOKEN_PKG_OPEN: u32 = 3;
pub const SPECIAL_TOKEN_PKG_CLOSE: u32 = 4;
pub const SPECIAL_TOKEN_CRATE_OPEN: u32 = 5;
pub const SPECIAL_TOKEN_CRATE_CLOSE: u32 = 6;
pub const SPECIAL_TOKEN_FILE_OPEN: u32 = 7;
pub const SPECIAL_TOKEN_FILE_CLOSE: u32 = 8;
pub const SPECIAL_TOKEN_MANIFEST_OPEN: u32 = 9;
pub const SPECIAL_TOKEN_MANIFEST_CLOSE: u32 = 10;
pub const SPECIAL_TOKEN_IMPORT: u32 = 11;
pub const SPECIAL_TOKEN_FUNC: u32 = 12;
pub const SPECIAL_TOKEN_STRUCT: u32 = 13;
pub const SPECIAL_TOKEN_IMPL: u32 = 14;
pub const SPECIAL_TOKEN_ENUM: u32 = 15;
pub const SPECIAL_TOKEN_TRAIT: u32 = 16;
pub const SPECIAL_TOKEN_MOD: u32 = 17;
pub const SPECIAL_TOKEN_TEST: u32 = 18;
pub const SPECIAL_TOKEN_DOC: u32 = 19;
pub const SPECIAL_TOKEN_TASK: u32 = 20;
pub const SPECIAL_TOKEN_BUILD_OK: u32 = 21;
pub const SPECIAL_TOKEN_BUILD_FAIL: u32 = 22;
// C-specific
pub const SPECIAL_TOKEN_HEADER: u32 = 23;
pub const SPECIAL_TOKEN_MACRO: u32 = 24;
pub const SPECIAL_TOKEN_UNION: u32 = 25;
pub const SPECIAL_TOKEN_EXTERN: u32 = 26;
// C++-specific
pub const SPECIAL_TOKEN_CLASS: u32 = 27;
pub const SPECIAL_TOKEN_TEMPLATE: u32 = 28;
// Python-specific
pub const SPECIAL_TOKEN_DECORATOR: u32 = 29;
pub const SPECIAL_TOKEN_ASYNC: u32 = 30;
pub const SPECIAL_TOKEN_YIELD: u32 = 31;
pub const SPECIAL_TOKEN_EXCEPT: u32 = 32;
pub const SPECIAL_TOKEN_WITH: u32 = 33;
pub const SPECIAL_TOKEN_LAMBDA: u32 = 34;
// C (revisited)
pub const SPECIAL_TOKEN_TYPEDEF: u32 = 35;
// C++ (revisited)
pub const SPECIAL_TOKEN_VIRTUAL: u32 = 36;
pub const SPECIAL_TOKEN_NAMESPACE: u32 = 37;
// Go-specific
pub const SPECIAL_TOKEN_GOROUTINE: u32 = 38;
pub const SPECIAL_TOKEN_CHANNEL: u32 = 39;
pub const SPECIAL_TOKEN_DEFER: u32 = 40;
pub const SPECIAL_TOKEN_INTERFACE: u32 = 41;
pub const SPECIAL_TOKEN_SELECT: u32 = 42;
// Java-specific
pub const SPECIAL_TOKEN_EXTENDS: u32 = 43;
pub const SPECIAL_TOKEN_STATIC: u32 = 44;
pub const SPECIAL_TOKEN_THROWS: u32 = 45;
pub const SPECIAL_TOKEN_SYNCHRONIZED: u32 = 46;
pub const SPECIAL_TOKEN_ABSTRACT: u32 = 47;
// TypeScript/JS + React/Next.js
pub const SPECIAL_TOKEN_EXPORT: u32 = 48;
pub const SPECIAL_TOKEN_CLIENT: u32 = 49;
pub const SPECIAL_TOKEN_SERVER: u32 = 50;
pub const SPECIAL_TOKEN_SUSPENSE: u32 = 51;
// C#-specific
pub const SPECIAL_TOKEN_PROPERTY: u32 = 52;
pub const SPECIAL_TOKEN_EVENT: u32 = 53;
pub const SPECIAL_TOKEN_LINQ: u32 = 54;
// Swift-specific
pub const SPECIAL_TOKEN_EXTENSION: u32 = 55;
pub const SPECIAL_TOKEN_GUARD: u32 = 56;
// Cross-language module construct
pub const SPECIAL_TOKEN_MODULE: u32 = 57;

pub const SPECIAL_TOKENS_RESERVED_END: u32 = 999;
pub const DEFAULT_VOCAB_SIZE: usize = 32_000;

pub const SPECIAL_TOKENS: [(&str, u32); 58] = [
    ("<PAD>", SPECIAL_TOKEN_PAD),
    ("<BOS>", SPECIAL_TOKEN_BOS),
    ("<EOS>", SPECIAL_TOKEN_EOS),
    ("<PKG>", SPECIAL_TOKEN_PKG_OPEN),
    ("</PKG>", SPECIAL_TOKEN_PKG_CLOSE),
    ("<CRATE path=\"...\">", SPECIAL_TOKEN_CRATE_OPEN),
    ("</CRATE>", SPECIAL_TOKEN_CRATE_CLOSE),
    ("<FILE path=\"...\">", SPECIAL_TOKEN_FILE_OPEN),
    ("</FILE>", SPECIAL_TOKEN_FILE_CLOSE),
    ("<MANIFEST>", SPECIAL_TOKEN_MANIFEST_OPEN),
    ("</MANIFEST>", SPECIAL_TOKEN_MANIFEST_CLOSE),
    ("<IMPORT>", SPECIAL_TOKEN_IMPORT),
    ("<FUNC>", SPECIAL_TOKEN_FUNC),
    ("<STRUCT>", SPECIAL_TOKEN_STRUCT),
    ("<IMPL>", SPECIAL_TOKEN_IMPL),
    ("<ENUM>", SPECIAL_TOKEN_ENUM),
    ("<TRAIT>", SPECIAL_TOKEN_TRAIT),
    ("<MOD>", SPECIAL_TOKEN_MOD),
    ("<TEST>", SPECIAL_TOKEN_TEST),
    ("<DOC>", SPECIAL_TOKEN_DOC),
    ("<TASK>", SPECIAL_TOKEN_TASK),
    ("<BUILD_OK>", SPECIAL_TOKEN_BUILD_OK),
    ("<BUILD_FAIL>", SPECIAL_TOKEN_BUILD_FAIL),
    ("<HEADER>", SPECIAL_TOKEN_HEADER),
    ("<MACRO>", SPECIAL_TOKEN_MACRO),
    ("<UNION>", SPECIAL_TOKEN_UNION),
    ("<EXTERN>", SPECIAL_TOKEN_EXTERN),
    ("<CLASS>", SPECIAL_TOKEN_CLASS),
    ("<TEMPLATE>", SPECIAL_TOKEN_TEMPLATE),
    ("<DECORATOR>", SPECIAL_TOKEN_DECORATOR),
    ("<ASYNC>", SPECIAL_TOKEN_ASYNC),
    ("<YIELD>", SPECIAL_TOKEN_YIELD),
    ("<EXCEPT>", SPECIAL_TOKEN_EXCEPT),
    ("<WITH>", SPECIAL_TOKEN_WITH),
    ("<LAMBDA>", SPECIAL_TOKEN_LAMBDA),
    ("<TYPEDEF>", SPECIAL_TOKEN_TYPEDEF),
    ("<VIRTUAL>", SPECIAL_TOKEN_VIRTUAL),
    ("<NAMESPACE>", SPECIAL_TOKEN_NAMESPACE),
    ("<GOROUTINE>", SPECIAL_TOKEN_GOROUTINE),
    ("<CHANNEL>", SPECIAL_TOKEN_CHANNEL),
    ("<DEFER>", SPECIAL_TOKEN_DEFER),
    ("<INTERFACE>", SPECIAL_TOKEN_INTERFACE),
    ("<SELECT>", SPECIAL_TOKEN_SELECT),
    ("<EXTENDS>", SPECIAL_TOKEN_EXTENDS),
    ("<STATIC>", SPECIAL_TOKEN_STATIC),
    ("<THROWS>", SPECIAL_TOKEN_THROWS),
    ("<SYNCHRONIZED>", SPECIAL_TOKEN_SYNCHRONIZED),
    ("<ABSTRACT>", SPECIAL_TOKEN_ABSTRACT),
    ("<EXPORT>", SPECIAL_TOKEN_EXPORT),
    ("<CLIENT>", SPECIAL_TOKEN_CLIENT),
    ("<SERVER>", SPECIAL_TOKEN_SERVER),
    ("<SUSPENSE>", SPECIAL_TOKEN_SUSPENSE),
    ("<PROPERTY>", SPECIAL_TOKEN_PROPERTY),
    ("<EVENT>", SPECIAL_TOKEN_EVENT),
    ("<LINQ>", SPECIAL_TOKEN_LINQ),
    ("<EXTENSION>", SPECIAL_TOKEN_EXTENSION),
    ("<GUARD>", SPECIAL_TOKEN_GUARD),
    ("<MODULE>", SPECIAL_TOKEN_MODULE),
];

#[derive(Debug, Clone)]
pub struct BpeTokenizer {
    inner: Tokenizer,
}

impl BpeTokenizer {
    /// Train from multiple corpus directories with stratified sampling.
    /// Each directory gets an equal share of the total sample to prevent
    /// any single language (e.g. Rust crates) from dominating the vocabulary.
    pub fn train_from_dirs(corpus_dirs: &[PathBuf], vocab_size: usize) -> Result<Self> {
        let max_total: usize =
            std::env::var("URSA_BPE_SAMPLE_SIZE").ok().and_then(|v| v.parse().ok()).unwrap_or(1_000_000);
        let per_dir = (max_total / corpus_dirs.len()).max(10_000);
        let mut all_files: Vec<String> = Vec::with_capacity(max_total);

        for dir in corpus_dirs {
            if !dir.exists() {
                eprintln!("[bpe] skip (not found): {}", dir.display());
                continue;
            }
            let sampled = collect_files_with_limit(dir, per_dir)?;
            eprintln!("[bpe] {}: sampled {} files (limit {per_dir})", dir.display(), sampled.len());
            all_files.extend(sampled);
        }

        if all_files.is_empty() {
            return Err(anyhow!("no training files found in any corpus dir"));
        }

        eprintln!("[bpe] stratified sample: {} files from {} dirs", all_files.len(), corpus_dirs.len());

        Self::train_from_file_list(all_files, vocab_size)
    }

    pub fn train_from_corpus(corpus_dir: &Path, vocab_size: usize) -> Result<Self> {
        let max_total: usize =
            std::env::var("URSA_BPE_SAMPLE_SIZE").ok().and_then(|v| v.parse().ok()).unwrap_or(1_000_000);
        let files = collect_files_with_limit(corpus_dir, max_total)?;
        if files.is_empty() {
            return Err(anyhow!("no training files found under {}", corpus_dir.display()));
        }
        Self::train_from_file_list(files, vocab_size)
    }

    fn train_from_file_list(files: Vec<String>, vocab_size: usize) -> Result<Self> {
        if files.is_empty() {
            return Err(anyhow!("no training files provided"));
        }

        let mut tokenizer = Tokenizer::new(BPE::default());
        tokenizer.with_pre_tokenizer(Some(ByteLevel::default()));
        tokenizer.with_decoder(Some(ByteLevel::default()));

        let special_tokens = SPECIAL_TOKENS.iter().map(|(token, _)| AddedToken::from(*token, true)).collect::<Vec<_>>();

        let trainer =
            BpeTrainer::builder().vocab_size(vocab_size).special_tokens(special_tokens).show_progress(false).build();
        let mut trainer = TrainerWrapper::from(trainer);

        // Write lossy-UTF-8-converted copies to temp dir, then stream via
        // train_from_files (zero RAM accumulation, handles any file encoding).
        let temp_dir = tempfile::tempdir().context("failed to create temp dir for BPE training")?;
        let mut valid_count = 0usize;
        for path_str in &files {
            let src = Path::new(path_str);
            let bytes = match std::fs::read(src) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let text = String::from_utf8_lossy(&bytes);
            let dest = temp_dir.path().join(valid_count.to_string());
            if std::fs::write(&dest, text.as_bytes()).is_ok() {
                valid_count += 1;
            }
        }
        let temp_paths: Vec<String> =
            (0..valid_count).map(|i| temp_dir.path().join(i.to_string()).to_string_lossy().to_string()).collect();
        eprintln!(
            "[tokenizer] wrote {valid_count}/{total} files to temp dir, streaming via train_from_files...",
            total = files.len()
        );
        tokenizer.train_from_files(&mut trainer, temp_paths).map_err(|e| anyhow!(e.to_string()))?;

        for (token, expected_id) in SPECIAL_TOKENS {
            let actual_id =
                tokenizer.token_to_id(token).ok_or_else(|| anyhow!("special token missing in vocab: {token}"))?;
            if actual_id != expected_id {
                return Err(anyhow!("special token ID mismatch for {token}: expected {expected_id}, got {actual_id}"));
            }
        }

        Ok(Self { inner: tokenizer })
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let inner = Tokenizer::from_file(path)
            .map_err(|e| anyhow!(e))
            .with_context(|| format!("failed to load tokenizer from {}", path.display()))?;
        Ok(Self { inner })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        self.inner
            .save(path, true)
            .map_err(|e| anyhow!(e))
            .with_context(|| format!("failed to save tokenizer to {}", path.display()))?;
        Ok(())
    }

    pub fn encode_to_ids(&self, text: &str) -> Result<Vec<u32>> {
        let encoding = self
            .inner
            .encode(EncodeInput::Single(text.into()), false)
            .map_err(|e| anyhow!(e))
            .context("failed to encode input text")?;
        Ok(encoding.get_ids().to_vec())
    }

    /// Encode text into token IDs, writing into a reusable buffer to avoid
    /// repeated large Vec allocations (which fragment the allocator).
    pub fn encode_to_ids_into(&self, text: &str, out: &mut Vec<u32>) -> Result<()> {
        let encoding = self
            .inner
            .encode(EncodeInput::Single(text.into()), false)
            .map_err(|e| anyhow!(e))
            .context("failed to encode input text")?;
        let ids = encoding.get_ids();
        out.clear();
        out.reserve(ids.len());
        out.extend_from_slice(ids);
        Ok(())
    }

    pub fn decode_ids(&self, ids: &[u32]) -> Result<String> {
        self.inner.decode(ids, false).map_err(|e| anyhow!(e)).context("failed to decode token IDs")
    }

    pub fn token_to_id(&self, token: &str) -> Option<u32> {
        self.inner.token_to_id(token)
    }

    pub fn vocab_size(&self) -> usize {
        self.inner.get_vocab_size(false)
    }
}

fn collect_files_with_limit(corpus_dir: &Path, max_files: usize) -> Result<Vec<String>> {
    let mut files = Vec::with_capacity(max_files);
    let mut seen: usize = 0;
    // Reservoir sampling: every qualifying file has equal probability of inclusion.
    // We never store more than max_files paths — critical for /corpus-fast with 10M+ files.
    for entry in WalkDir::new(corpus_dir) {
        let entry = entry.with_context(|| format!("failed to walk {}", corpus_dir.display()))?;
        if entry.file_type().is_file() {
            let path = entry.path();
            let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
            if !matches!(
                extension,
                // Must match source_extensions in corpus.rs — every language in the corpus
                "rs" | "c"
                    | "h"
                    | "cpp"
                    | "hpp"
                    | "cc"
                    | "hh"
                    | "cxx"
                    | "hxx"
                    | "py"
                    | "pyi"
                    | "ts"
                    | "tsx"
                    | "js"
                    | "jsx"
                    | "mjs"
                    | "go"
                    | "java"
                    | "kt"
                    | "kts"
                    | "swift"
                    | "cs"
                    | "m"
                    | "mm"
                    | "rb"
                    | "php"
                    | "pl"
                    | "pm"
                    | "el"
                    | "lisp"
                    | "clj"
                    | "ex"
                    | "exs"
                    | "hs"
                    | "ml"
                    | "mli"
                    | "scala"
                    | "zig"
                    | "nim"
                    | "v"
                    | "odin"
                    | "lua"
                    | "r"
                    | "jl"
                    | "glsl"
                    | "wgsl"
                    | "hlsl"
                    | "cu"
                    | "cuh"
                    | "sh"
                    | "bash"
                    | "zsh"
                    | "fish"
                    | "sql"
                    | "proto"
                    | "graphql"
                    | "toml"
                    | "yaml"
                    | "yml"
                    | "json"
                    | "xml"
                    | "ron"
                    | "md"
                    | "mdx"
                    | "rst"
                    | "txt"
                    | "css"
                    | "scss"
                    | "less"
                    | "html"
                    | "htm"
                    | "svelte"
                    | "vue"
                    | "cmake"
                    | "makefile"
                    | "mk"
                    | "dockerfile"
            ) {
                continue;
            }
            if path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with('.')) {
                continue;
            }
            seen += 1;
            let path_str = path.to_string_lossy().to_string();
            if files.len() < max_files {
                files.push(path_str);
            } else {
                // Reservoir sampling: replace with decreasing probability
                let idx = rand::rng().random_range(0..seen);
                if idx < max_files {
                    files[idx] = path_str;
                }
            }
        }
    }
    files.sort();
    eprintln!("[tokenizer] collected {count} files (reservoir-sampled from {seen} total)", count = files.len());
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_token_ids_are_hardcoded_from_zero_to_twenty_two() {
        for (expected_idx, (_, token_id)) in SPECIAL_TOKENS.iter().enumerate() {
            assert_eq!(*token_id as usize, expected_idx);
        }
        assert!(SPECIAL_TOKENS_RESERVED_END >= 22);
    }

    #[test]
    fn tokenizer_round_trips_special_and_file_boundary_tokens() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let corpus_file = temp_dir.path().join("sample.txt");
        let mut corpus = String::from(
            "<BOS> <PKG> <MANIFEST> [package] name = \"ursa-core\" </MANIFEST> <FILE path=\"src/lib.rs\"> pub fn \
             sample() {} </FILE> </PKG> <EOS>\n",
        );
        for i in 0..10_000 {
            corpus.push_str(&format!("token_{i} "));
        }
        std::fs::write(&corpus_file, corpus).expect("write corpus");

        let tokenizer = BpeTokenizer::train_from_corpus(temp_dir.path(), DEFAULT_VOCAB_SIZE).expect("train tokenizer");

        for (token, expected_id) in SPECIAL_TOKENS {
            assert_eq!(tokenizer.token_to_id(token), Some(expected_id));
        }

        // When the training corpus is small (~10K unique tokens here),
        // BPE may not reach the full target vocab size because it runs out of
        // merge candidates. Accept any size between corpus unique count and target.
        let actual = tokenizer.vocab_size();
        // iter0 seed uses 8K vocab — allow down to 8_000
        assert!(
            actual >= 8_000 && actual <= DEFAULT_VOCAB_SIZE,
            "vocab size {actual} should be between 8_000 and {DEFAULT_VOCAB_SIZE}"
        );

        let text = "<BOS> <FILE path=\"src/lib.rs\"> fn x() {} </FILE> <EOS>";
        let ids = tokenizer.encode_to_ids(text).expect("encode");
        let decoded = tokenizer.decode_ids(&ids).expect("decode");

        assert!(decoded.contains("<BOS>"));
        assert!(decoded.contains("</FILE>"));
        assert!(decoded.contains("<FILE path=\"src/lib.rs\">"));
    }
}
