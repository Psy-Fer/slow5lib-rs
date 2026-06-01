# Reading

## Sequential access

`Slow5Reader` reads records one at a time, in file order. It works on both `.slow5` text files and `.blow5` binary files -- the format is detected from the file contents, not the extension.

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

`records()` yields fully decompressed `Record` values. For each record, primary fields are available directly:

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

### Converting to picoamperes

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

### Separating I/O from decompression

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

---

## Indexed random access

`Slow5IndexedReader` loads the `.blow5.idx` (or `.slow5.idx`) index and provides `get()` for random access by read ID. If the index file does not exist, it is built automatically from the data file and written to disk.

```rust,no_run
use slow5lib::{Slow5IndexedReader, Result};

fn main() -> Result<()> {
    let reader = Slow5IndexedReader::open("reads.blow5")?;

    let rec = reader.get("50abece6-9476-46be-a86f-d48cc3fddeb6")?;
    println!("{} samples", rec.raw_signal.len());
    Ok(())
}
```

`Slow5IndexedReader` is `Send + Sync`. Multiple threads can call `get()` concurrently without locking -- each call is an independent `pread` + decompress unit:

```rust,no_run
use slow5lib::Slow5IndexedReader;
use rayon::prelude::*;

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let ids = vec!["id-a", "id-b", "id-c"];

let records: Vec<_> = ids.par_iter()
    .map(|id| reader.get(id).unwrap())
    .collect();
```

### Listing all read IDs

```rust,no_run
# use slow5lib::Slow5IndexedReader;
let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
for id in reader.read_ids() {
    println!("{id}");
}
```

### Accessing file header

Both reader types expose the parsed file header:

```rust,no_run
# use slow5lib::Slow5IndexedReader;
let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let header = reader.header();
println!("version: {}.{}.{}", header.version.0, header.version.1, header.version.2);
println!("record compression: {:?}", header.record_compression);
println!("signal compression: {:?}", header.signal_compression);
```

---

## Auxiliary fields

Auxiliary fields are stored in `rec.aux` as a `HashMap<String, AuxValue>`. Values are typed -- the exact variant depends on the field's declared type in the file header.

```rust,no_run
use slow5lib::{Slow5IndexedReader, AuxValue};

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let rec = reader.get("50abece6-9476-46be-a86f-d48cc3fddeb6").unwrap();

// channel_number is stored as char* in the SLOW5/BLOW5 format
if let Some(AuxValue::String(ch)) = rec.aux.get("channel_number") {
    println!("channel: {ch}");
}

// median_before is a double
if let Some(AuxValue::Double(mb)) = rec.aux.get("median_before") {
    println!("median_before: {mb:.3}");
}

// Missing values are represented as AuxValue::Missing
if let Some(AuxValue::Missing) | None = rec.aux.get("open_pore_level") {
    println!("open_pore_level not present");
}
```

Common auxiliary field types from a real PromethION run:

| Field | SLOW5 type | Rust variant |
|---|---|---|
| `channel_number` | `char*` | `AuxValue::String` |
| `median_before` | `double` | `AuxValue::Double` |
| `read_number` | `int32_t` | `AuxValue::Int32` |
| `start_mux` | `uint8_t` | `AuxValue::UInt8` |
| `start_time` | `uint64_t` | `AuxValue::UInt64` |
| `end_reason` | `enum{...}` | `AuxValue::Enum(u8)` |
| `tracked_scaling_shift` | `float` | `AuxValue::Float` |

Enum fields are stored as a `u8` index into the variant list declared in the file header. To get the variant name:

```rust,no_run
use slow5lib::{Slow5IndexedReader, AuxValue, AuxType};

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let rec = reader.get("some-read-id").unwrap();

if let Some(AuxValue::Enum(idx)) = rec.aux.get("end_reason") {
    // Find the enum type in the header to get variant names
    let header = reader.header();
    if let Some(pos) = header.aux_meta.names.iter().position(|n| n == "end_reason") {
        if let AuxType::Enum(variants) = &header.aux_meta.types[pos] {
            println!("end_reason: {}", variants[*idx as usize]);
        }
    }
}
```
