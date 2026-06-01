# Parallel decompression

Enable the `rayon` feature to unlock parallel decompression:

```toml
[dependencies]
slow5lib = { version = "0.1", features = ["rayon"] }
```

## How it works

BLOW5 decompression has two distinct costs:

1. **I/O** -- reading compressed bytes from disk. Sequential, limited by storage bandwidth.
2. **Decompression** -- Zstd or Zlib block decompress, then SVB-ZD signal decode. CPU-bound per record, fully independent across records.

The `records_raw()` iterator handles step 1 only, yielding `RawRecord` values. Step 2 (`decompress()`) is a standalone, self-contained operation. This split lets rayon distribute decompression across threads while I/O stays on one thread -- which is the natural ceiling since disk is typically the bottleneck.

## par_records

The simplest API: a rayon parallel iterator that combines I/O and decompression:

```rust,no_run
use slow5lib::Slow5Reader;
use rayon::prelude::*;

let mut reader = Slow5Reader::open("reads.blow5").unwrap();
let total_samples: usize = reader
    .par_records()
    .map(|r| r.unwrap().raw_signal.len())
    .sum();
```

`par_records()` uses `par_bridge()` internally. It is equivalent to the manual pattern below, but more concise.

## Manual par_bridge

For more control over the pipeline -- for example, to add filtering or record the order of I/O:

```rust,no_run
use slow5lib::Slow5Reader;
use rayon::prelude::*;

let mut reader = Slow5Reader::open("reads.blow5").unwrap();
let total_samples: usize = reader
    .records_raw()
    .par_bridge()
    .map(|r| {
        let rec = r.unwrap().decompress().unwrap();
        rec.raw_signal.len()
    })
    .sum();
```

`par_bridge()` feeds `RawRecord` values to rayon's thread pool as they arrive from the sequential I/O iterator. Order of processing is not guaranteed.

## Indexed parallel access

`Slow5IndexedReader` is `Send + Sync`, so it is naturally parallel. Any number of threads can call `get()` concurrently -- each call is an independent `pread` + decompress unit with no shared state:

```rust,no_run
use slow5lib::Slow5IndexedReader;
use rayon::prelude::*;

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let ids: Vec<String> = reader.read_ids().map(str::to_string).collect();

let total_samples: usize = ids.par_iter()
    .map(|id| reader.get(id).unwrap().raw_signal.len())
    .sum();
```

## When parallelism helps

Parallel decompression outperforms sequential when the CPU cost of decompression is significant relative to I/O. For Zstd + SVB-ZD compressed files, each record requires block decompression and signal decoding -- this is enough CPU work that even a few cores make a measurable difference on NVMe storage.

For small files (a few hundred reads), the rayon thread-pool overhead may dominate. For large files -- particularly on fast NVMe or memory-resident data -- `par_records()` substantially increases throughput.

The criterion benchmarks in `benches/parallel.rs` measure the crossover point on your hardware:

```bash
cargo bench --bench parallel --features rayon
```
