# Auxiliary fields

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

// Missing values use AuxValue::Missing
if let Some(AuxValue::Missing) | None = rec.aux.get("open_pore_level") {
    println!("open_pore_level not present");
}
```

## Common field types

From a typical PromethION run:

| Field | SLOW5 type | Rust variant |
|---|---|---|
| `channel_number` | `char*` | `AuxValue::String` |
| `median_before` | `double` | `AuxValue::Double` |
| `read_number` | `int32_t` | `AuxValue::Int32` |
| `start_mux` | `uint8_t` | `AuxValue::UInt8` |
| `start_time` | `uint64_t` | `AuxValue::UInt64` |
| `end_reason` | `enum{...}` | `AuxValue::Enum(u8)` |
| `tracked_scaling_shift` | `float` | `AuxValue::Float` |

## Enum fields

Enum fields are stored as a `u8` index into the variant list declared in the file header. To resolve the name:

```rust,no_run
use slow5lib::{Slow5IndexedReader, AuxValue, AuxType};

let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let rec = reader.get("some-read-id").unwrap();

if let Some(AuxValue::Enum(idx)) = rec.aux.get("end_reason") {
    let header = reader.header();
    if let Some(pos) = header.aux_meta.names.iter().position(|n| n == "end_reason") {
        if let AuxType::Enum(variants) = &header.aux_meta.types[pos] {
            println!("end_reason: {}", variants[*idx as usize]);
        }
    }
}
```

## Listing declared fields

The header's `aux_meta` describes every field the file was written with:

```rust,no_run
# use slow5lib::Slow5IndexedReader;
let reader = Slow5IndexedReader::open("reads.blow5").unwrap();
let meta = &reader.header().aux_meta;
for (name, typ) in meta.names.iter().zip(meta.types.iter()) {
    println!("{name}: {typ:?}");
}
```
