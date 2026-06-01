# Writing

`Slow5Writer` writes BLOW5 binary files and SLOW5 text files. The output format is detected from the path extension: `.blow5` produces binary, `.slow5` produces text.

## Basic BLOW5 write

```rust,no_run
use slow5lib::{Slow5Writer, Record, Result};
use slow5lib::header::{Header, RecordCompression, SignalCompression, ReadGroup};
use slow5lib::aux::AuxMeta;

fn main() -> Result<()> {
    let header = Header {
        version: (0, 2, 0),
        num_read_groups: 1,
        record_compression: RecordCompression::Zstd,
        signal_compression: SignalCompression::SvbZd,
        read_groups: vec![ReadGroup::default()],
        aux_meta: AuxMeta::default(),
    };

    let mut writer = Slow5Writer::create("out.blow5", header)?;

    let record = Record {
        read_id: "read-001".into(),
        read_group: 0,
        digitisation: 2048.0,
        offset: -224.0,
        range: 1463.0,
        sampling_rate: 4000.0,
        raw_signal: vec![512i16, 515, 510, 518],
        aux: Default::default(),
    };

    writer.write(&record)?;
    writer.finish()?;
    Ok(())
}
```

`finish()` writes the BLOW5 EOF marker. It must be called -- dropping the writer without calling `finish()` produces a truncated file that other tools will reject.

## Writing SLOW5 text

Pass a `.slow5` path and set `RecordCompression::None` and `SignalCompression::None` (text format does not support compression):

```rust,no_run
use slow5lib::{Slow5Writer, Record, Result};
use slow5lib::header::{Header, RecordCompression, SignalCompression, ReadGroup};
use slow5lib::aux::AuxMeta;

fn main() -> Result<()> {
    let header = Header {
        version: (0, 2, 0),
        num_read_groups: 1,
        record_compression: RecordCompression::None,
        signal_compression: SignalCompression::None,
        read_groups: vec![ReadGroup::default()],
        aux_meta: AuxMeta::default(),
    };

    let mut writer = Slow5Writer::create("out.slow5", header)?;
    // write records ...
    writer.finish()?;
    Ok(())
}
```

## Compression options

The recommended default for new files is `Zstd` + `SvbZd`. See [Compression](compression.md) for the full options table.

## Writing with auxiliary fields

Declare the aux schema in the header, then populate `rec.aux` when writing each record:

```rust,no_run
use std::collections::HashMap;
use slow5lib::{Slow5Writer, Record, Result, AuxValue};
use slow5lib::header::{Header, RecordCompression, SignalCompression, ReadGroup};
use slow5lib::aux::{AuxMeta, AuxType};

fn main() -> Result<()> {
    let aux_meta = AuxMeta {
        names: vec!["channel_number".into(), "median_before".into()],
        types: vec![AuxType::String, AuxType::Double],
    };

    let header = Header {
        version: (0, 2, 0),
        num_read_groups: 1,
        record_compression: RecordCompression::Zstd,
        signal_compression: SignalCompression::SvbZd,
        read_groups: vec![ReadGroup::default()],
        aux_meta,
    };

    let mut writer = Slow5Writer::create("out.blow5", header)?;

    let mut aux = HashMap::new();
    aux.insert("channel_number".into(), AuxValue::String("42".into()));
    aux.insert("median_before".into(), AuxValue::Double(175.3));

    let record = Record {
        read_id: "read-001".into(),
        read_group: 0,
        digitisation: 2048.0,
        offset: -224.0,
        range: 1463.0,
        sampling_rate: 4000.0,
        raw_signal: vec![512i16, 515, 510, 518],
        aux,
    };

    writer.write(&record)?;
    writer.finish()?;
    Ok(())
}
```

Fields not present in `rec.aux` are written as missing values (type-specific sentinels in BLOW5, `.` in SLOW5).

## Read groups

Each record has a `read_group` index referring to a `ReadGroup` in the header. For single-experiment files, use one read group:

```rust,no_run
use slow5lib::header::ReadGroup;
use std::collections::HashMap;

let mut attrs = HashMap::new();
attrs.insert("experiment_name".into(), "my_run".into());
attrs.insert("flow_cell_id".into(), "FAB12345".into());

let rg = ReadGroup { attributes: attrs };
```

Attributes are free-form key-value strings. Common keys from a PromethION run include `flow_cell_id`, `experiment_name`, `device_id`, `basecall_config_filename`, and `guppy_version`.
