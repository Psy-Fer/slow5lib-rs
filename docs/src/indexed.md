# Indexed random access

`Slow5IndexedReader` loads the `.blow5.idx` (or `.slow5.idx`) index and provides `get()` for random access by read ID. If the index file does not exist it is built automatically and written to disk.

```rust,no_run
use slow5lib::{Slow5IndexedReader, Result};

fn main() -> Result<()> {
    let reader = Slow5IndexedReader::open("reads.blow5")?;

    let rec = reader.get("50abece6-9476-46be-a86f-d48cc3fddeb6")?;
    println!("{} samples", rec.raw_signal.len());
    Ok(())
}
```

`Slow5IndexedReader` is `Send + Sync`. Multiple threads can call `get()` concurrently without locking -- each call is an independent `pread` + decompress unit with no shared mutable state:

```rust,no_run
use slow5lib::Slow5IndexedReader;
use rayon::prelude::*;

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let ids = vec!["id-a", "id-b", "id-c"];

let records: Vec<_> = ids.par_iter()
    .map(|id| reader.get(id).unwrap())
    .collect();
```

## Listing all read IDs

```rust,no_run
# use slow5lib::Slow5IndexedReader;
let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
for id in reader.read_ids() {
    println!("{id}");
}
```

## Accessing the file header

Both reader types expose the parsed file header:

```rust,no_run
# use slow5lib::Slow5IndexedReader;
let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let header = reader.header();
println!("version: {}.{}.{}", header.version.0, header.version.1, header.version.2);
println!("record compression: {:?}", header.record_compression);
println!("signal compression: {:?}", header.signal_compression);
```
