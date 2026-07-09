# Compression

BLOW5 uses two independent compression layers:

- **Record compression**: applied to the entire binary record (all fields). Options: None, Zlib, Zstd.
- **Signal compression**: applied to the raw signal array before record compression. Options: None, SVB-ZD, ex-zd.

## Options

| Record compression | Signal compression | Notes |
|---|---|---|
| None | None | Uncompressed. Output is byte-identical to C library. |
| None | SVB-ZD | Signal compressed only. Output is byte-identical to C library. |
| None | ex-zd | Signal compressed only. Output is byte-identical to C library. |
| Zstd | SVB-ZD | **Recommended default.** Matches slow5tools' own default; smallest files, fastest random access. |
| Zstd | ex-zd | Alternative signal codec; whether it beats SVB-ZD on size depends on how exception-heavy the signal is. |
| Zstd | None | Smaller than uncompressed, no signal compression cost. |
| Zlib | SVB-ZD | Use when Zstd support is unavailable in downstream tools. |
| Zlib | ex-zd | Use when Zstd support is unavailable in downstream tools. |
| Zlib | None | |

## Recommendations

**For new files**, use `Zstd` + `SvbZd`. This matches slow5tools' own default and produces the smallest files with the best random-access performance (Zstd decodes faster than Zlib). `ExZd` is available as an alternative signal codec -- whether it compresses better depends on how often samples exceed the single-byte exception threshold after quantization, so measure on your own data before switching.

**For maximum compatibility with older tools**, use `Zlib` + `SvbZd` or `Zlib` + `ExZd`.

**For human-readable output** or simple tooling, write SLOW5 text (`RecordCompression::None` + `SignalCompression::None` with a `.slow5` path).

## SVB-ZD

SVB-ZD (StreamVByte + zigzag delta) encodes the signal as follows:

1. **Delta encoding**: each sample is replaced by the difference from the previous sample.
2. **Zigzag encoding**: signed deltas are mapped to unsigned integers so small negative values remain small.
3. **StreamVByte**: variable-length byte packing that exploits the small magnitude of most zigzag-encoded deltas.

This is implemented via the [`svb`](https://crates.io/crates/svb) crate, which uses SIMD acceleration (AVX2, SSSE3, NEON) where available.

Wire format: `[n: u32 le][SVB data...]` where `n` is the number of samples (not bytes).

## ex-zd

ex-zd improves on SVB-ZD with a quantization pre-pass and a PFOR-style patched/exception scheme:

1. **Quantize-trailing-shift (qts)**: finds the largest shift `q` (capped at 5) such that every sample's low `q` bits are zero across the whole sequence, exploiting ADC quantization granularity, then right-shifts all samples by `q`. Lossless -- reversed with a left-shift by `q` on decode.
2. **Zigzag-delta**: the same delta + zigzag transform as SVB-ZD, but staying in the 16-bit domain rather than widening to 32-bit for StreamVByte.
3. **Patched/exception encoding**: values that fit in a byte are stored as literal bytes in stream order; values that don't fit ("exceptions") are pulled out into separate position and residual-value arrays, StreamVByte-encoded.

This is implemented via the [`svb`](https://crates.io/crates/svb) crate's `encode_exzd`/`decode_exzd` (and the reusable-scratch `ExzdDecoder` for decoding many small reads without a fresh allocation per call), wire-compatible with the C library's `SLOW5_COMPRESS_EX_ZD`.

Wire format: a self-describing frame, `[version: u8][nin: u64 le][q: u8][ex-zd payload...]` -- no separate length prefix is needed since the sample count is embedded in the frame.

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
