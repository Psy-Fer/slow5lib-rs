# slow5lib

`slow5lib` is a Rust library for reading and writing **SLOW5** and **BLOW5** files -- the file formats used to store raw Oxford Nanopore Technologies sequencing signal data.

> **This is an independent Rust re-implementation of [hasindu2008/slow5lib](https://github.com/hasindu2008/slow5lib). It is not a port, not a wrapper, and shares no code with the original C library. The C implementation is the authoritative specification for wire format and behaviour; this crate is designed to be wire-compatible with it.**

## What are SLOW5 and BLOW5?

SLOW5 and BLOW5 were designed by [Hasindu Gamaarachchi](https://github.com/hasindu2008) as a simpler, more performant alternative to FAST5 and POD5 for storing nanopore signal data.

- **SLOW5** is a tab-separated text format. Human-readable, trivially processable with standard Unix tools.
- **BLOW5** is the binary equivalent: the same data, smaller files, and faster I/O. Records can be block-compressed with Zstd or Zlib, and the raw signal array can be compressed with SVB-ZD (StreamVByte with delta and zigzag encoding).

Both formats store one record per read, each containing:
- Primary fields: `read_id`, `raw_signal`, and calibration parameters (`digitisation`, `offset`, `range`, `sampling_rate`)
- Optional auxiliary fields: per-read metadata such as `channel_number`, `median_before`, `start_time`, `end_reason`, and others

## Design

**No mmap.** The library uses `BufReader<File>` for sequential reads and `FileExt::read_at` (pread) for indexed access. Memory-mapped I/O is deliberately excluded -- it is the main source of poor memory behaviour in C/Python implementations of similar formats (like pod5).

**Two reader types, two access patterns.** `Slow5Reader` is a sequential cursor (not `Sync`). `Slow5IndexedReader` is `Send + Sync` and supports concurrent `get()` calls from multiple threads without locking.

**I/O and decompression are decoupled.** `records_raw()` yields compressed `RawRecord` values (I/O only, no CPU work). `RawRecord::decompress()` pays the decompression cost. Splitting them lets rayon parallelize decompression while disk reads stay sequential on one thread.

## Compatibility

This crate targets wire compatibility with [hasindu2008/slow5lib](https://github.com/hasindu2008/slow5lib) and [slow5tools](https://github.com/hasindu2008/slow5tools). Files written by this library can be read by slow5tools, and files written by slow5tools can be read by this library.

## Resources

- [API reference (docs.rs)](https://docs.rs/slow5lib)
- [GitHub repository](https://github.com/Psy-Fer/slow5lib-rs)
- [Original C library](https://github.com/hasindu2008/slow5lib)
- [slow5tools](https://github.com/hasindu2008/slow5tools)
- [SLOW5 format specification](https://hasindu2008.github.io/slow5specs)

## Citation

If you use SLOW5/BLOW5 in your research, please cite:

Gamaarachchi, H., Samarakoon, H., Jenner, S.P. et al. Fast nanopore sequencing data analysis with SLOW5. *Nat Biotechnol* **40**, 1026-1029 (2022). <https://doi.org/10.1038/s41587-021-01147-4>

Samarakoon, H., Ferguson, J.M., Jenner, S.P. et al. Flexible and efficient handling of nanopore sequencing signal data with slow5tools. *Genome Biol* **24**, 69 (2023). <https://doi.org/10.1186/s13059-023-02910-3>
