# Compression

BLOW5 uses two independent compression layers:

- **Record compression**: applied to the entire binary record (all fields). Options: None, Zlib, Zstd.
- **Signal compression**: applied to the raw signal array before record compression. Options: None, SVB-ZD.

## Options

| Record compression | Signal compression | Notes |
|---|---|---|
| None | None | Uncompressed. Output is byte-identical to C library. |
| None | SVB-ZD | Signal compressed only. Output is byte-identical to C library. |
| Zstd | SVB-ZD | **Recommended default.** Smallest files, fastest random access. |
| Zstd | None | Smaller than uncompressed, no signal compression cost. |
| Zlib | SVB-ZD | Use when Zstd support is unavailable in downstream tools. |
| Zlib | None | |

## Recommendations

**For new files**, use `Zstd` + `SvbZd`. This matches slow5tools' default and produces the smallest files with the best random-access performance (Zstd decodes faster than Zlib).

**For maximum compatibility with older tools**, use `Zlib` + `SvbZd`.

**For human-readable output** or simple tooling, write SLOW5 text (`RecordCompression::None` + `SignalCompression::None` with a `.slow5` path).

## SVB-ZD

SVB-ZD (StreamVByte + zigzag delta) encodes the signal as follows:

1. **Delta encoding**: each sample is replaced by the difference from the previous sample.
2. **Zigzag encoding**: signed deltas are mapped to unsigned integers so small negative values remain small.
3. **StreamVByte**: variable-length byte packing that exploits the small magnitude of most zigzag-encoded deltas.

This is implemented via the [`svb`](https://crates.io/crates/svb) crate, which uses SIMD acceleration (AVX2, SSSE3, NEON) where available.

Wire format: `[n: u32 le][SVB data...]` where `n` is the number of samples (not bytes).

## Zstd

Record compression level 1, matching the C library default (`ZSTD_compress` with level 1). The frame header includes the content size field, which the C library requires for decompression via `ZSTD_getFrameContentSize`.

## Zlib

Deflate at level 1, matching the C library default (`compress2` with `Z_BEST_SPEED`).

## Checking a file's compression

```rust,no_run
use slow5lib::Slow5IndexedReader;

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let h = reader.header();
println!("record: {:?}", h.record_compression);
println!("signal: {:?}", h.signal_compression);
```
