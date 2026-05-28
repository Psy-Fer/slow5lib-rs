# Contributing

## Running tests

```bash
cargo test                        # all tests
cargo test <name>                 # single test by name substring
cargo fmt --check                 # formatting (matches CI)
cargo clippy -- -D clippy::all   # lints (matches CI)
cargo doc --no-deps --all-features  # docs must be warning-free
```

## Fuzz targets

```bash
cargo +nightly fuzz run blow5_reader
cargo +nightly fuzz run slow5_reader
cargo +nightly fuzz run svbzd_decode
```

## Rules

- Wire compatibility with hasindu2008/slow5lib is non-negotiable. Changes to encode/decode logic must be validated against the C library output. Where the SLOW5 spec and the C implementation disagree, follow the C implementation.
- No `mmap` anywhere. Use `BufReader<File>` for sequential reads and `FileExt::read_at` for indexed random access.
- All CI jobs must pass: fmt, clippy, test (Linux x86-64, Linux AArch64, macOS ARM), MSRV (1.87), doc.

See [CLAUDE.md](CLAUDE.md) for full architecture details.

## AI assistance

This library was developed with AI assistance (Claude). The architecture decisions, wire-compatibility validation, and algorithm choices are the author's own; AI tooling served as an accelerator over existing skill, not a replacement for it.
