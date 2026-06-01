# Installation

Add `slow5lib` to your `Cargo.toml`:

```toml
[dependencies]
slow5lib = "0.1"
```

## Features

### Parallel decompression

The `rayon` feature enables `Slow5Reader::par_records()` and makes `records_raw()` usable with `par_bridge()` for parallel decompression:

```toml
[dependencies]
slow5lib = { version = "0.1", features = ["rayon"] }
```

See the [Parallel decompression](parallel.md) chapter for details.

## MSRV

The minimum supported Rust version is **1.87** (edition 2024).
