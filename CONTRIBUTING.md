# Contributing

## Pull requests

Open PRs against the `dev` branch, not `main`. The `dev` branch does not exist yet -- it will be created after the first release is cut.

## Running tests

```bash
cargo test                           # all tests
cargo test <name>                    # single test by name substring
cargo fmt --check                    # formatting (matches CI)
cargo clippy -- -D clippy::all      # lints (matches CI)
cargo doc --no-deps --all-features  # docs must be warning-free
```

## Parity tests

`tests/parity.rs` compares Rust writer output against committed reference files produced by slow5tools v1.3.0. These are byte-identical for deterministic compression combos and value-level for Zstd/Zlib.

`tests/c_parity.rs` runs live against `slow5tools` on PATH. Tests skip automatically if `slow5tools` is not found or `tests/data/small.blow5` is absent. They do not need the `#[ignore]` attribute.

## Fuzz targets

Requires nightly and `cargo-fuzz`:

```bash
cargo +nightly fuzz run blow5_reader
cargo +nightly fuzz run slow5_reader
cargo +nightly fuzz run svbzd_decode
```

Corpus and artifacts live under `fuzz/corpus/` and `fuzz/artifacts/`.

## Benchmarks

```bash
cargo bench --bench throughput                  # sequential read throughput
cargo bench --bench indexed                     # indexed random access
cargo bench --bench parallel --features rayon  # parallel decompression
```

Criterion HTML reports land in `target/criterion/`.

## Rules

- Wire compatibility with hasindu2008/slow5lib is non-negotiable. Changes to encode/decode logic must be validated against the C library output. Where the SLOW5 spec and the C implementation disagree, follow the C implementation.
- No `mmap` anywhere. Use `BufReader<File>` for sequential reads and `FileExt::read_at` for indexed random access.
- All CI jobs must pass: fmt, clippy, test (Linux x86-64, Linux AArch64, macOS ARM), MSRV (1.87), doc.

## AI assistance

This library was developed with AI assistance (Claude). The architecture decisions, wire-compatibility validation, and algorithm choices are the author's own; AI tooling served as an accelerator over existing skill, not a replacement for it.
