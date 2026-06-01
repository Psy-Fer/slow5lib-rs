# Sequential access

`Slow5Reader` reads records one at a time, in file order. It works on both `.slow5` text files and `.blow5` binary files.

```rust,no_run
use slow5lib::{Slow5Reader, Result};

fn main() -> Result<()> {
    let mut reader = Slow5Reader::open("reads.blow5")?;
    for record in reader.records() {
        let rec = record?;
        println!("{}: {} samples", rec.read_id, rec.raw_signal.len());
    }
    Ok(())
}
```

`records()` yields fully decompressed `Record` values. Primary fields are available directly:

| Field | Type | Description |
|---|---|---|
| `read_id` | `String` | Unique read identifier (UUID) |
| `read_group` | `u32` | Read group index |
| `digitisation` | `f64` | ADC digitisation value |
| `offset` | `f64` | Calibration offset |
| `range` | `f64` | Calibration range |
| `sampling_rate` | `f64` | Sampling rate in Hz |
| `raw_signal` | `Vec<i16>` | Raw ADC signal samples |
| `aux` | `HashMap<String, AuxValue>` | Auxiliary fields |

## Converting to picoamperes

Raw signal values are ADC counts. To convert to picoamperes:

```rust,no_run
# use slow5lib::Slow5Reader;
# let mut reader = Slow5Reader::open("reads.blow5").unwrap();
# for record in reader.records() {
#     let rec = record.unwrap();
let pa: Vec<f32> = rec.raw_signal.iter()
    .map(|&s| (s as f64 + rec.offset) * rec.range / rec.digitisation)
    .map(|v| v as f32)
    .collect();
# }
```

## Separating I/O from decompression

`records_raw()` yields `RawRecord` values -- compressed bytes with parsed primary fields, no decompression. Call `decompress()` separately when you want the signal:

```rust,no_run
use slow5lib::{Slow5Reader, Result};

fn main() -> Result<()> {
    let mut reader = Slow5Reader::open("reads.blow5")?;
    for raw in reader.records_raw() {
        let raw = raw?;
        // Inspect primary fields without paying decompression cost:
        println!("id: {}", raw.read_id);

        // Decompress when needed:
        let rec = raw.decompress()?;
        println!("  {} samples", rec.raw_signal.len());
    }
    Ok(())
}
```

This split is the hook for parallel decompression. See [Parallel decompression](parallel.md).
