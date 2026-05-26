/// SLOW5 text format parser and writer helpers.
///
/// Wire layout of the file header (all lines terminated by `\n`):
///
/// ```text
/// #slow5_version  {major}.{minor}.{patch}
/// #num_read_groups  {n}
/// @attr_name  val_rg0  [val_rg1 ...]      (one value per read group, tab-separated)
/// ...
/// #type0  type1  ...                       (primary + aux field types)
/// #col0   col1   ...                       (primary + aux field names)
/// ```
///
/// Data lines are tab-separated with the signal field containing comma-separated i16 values.
///
/// References: hasindu2008/slow5lib slow5.c `slow5_hdr_init` (text branch) and
/// `slow5_hdr_to_mem` (text branch).
use std::collections::BTreeSet;
use std::io::{BufRead, Write};

use crate::Result;
use crate::error::SlowError;
use crate::header::{Header, ReadGroup, RecordCompression, SignalCompression};
use crate::record::{RawRecord, Record};

/// Type header line for the eight primary fields.
const TYPE_LINE: &str = "#char*\tuint32_t\tdouble\tdouble\tdouble\tdouble\tuint64_t\tint16_t*\n";

/// Column name header line for the eight primary fields.
const COL_LINE: &str = "#read_id\tread_group\tdigitisation\toffset\trange\tsampling_rate\tlen_raw_signal\traw_signal\n";

/// Column indices for the eight mandatory primary fields within a data record line.
pub(crate) struct PrimaryColIndices {
    pub read_id: usize,
    pub read_group: usize,
    pub digitisation: usize,
    pub offset: usize,
    pub range: usize,
    pub sampling_rate: usize,
    pub len_raw_signal: usize,
    pub raw_signal: usize,
}

/// Parse the SLOW5 text header from `reader`.
///
/// On return, the reader is positioned at the first data record line.
#[allow(unused_assignments)] // col_idx initial None is always overwritten before it is read
pub(crate) fn parse_header(reader: &mut impl BufRead) -> Result<(Header, PrimaryColIndices)> {
    let mut version = (0u8, 0u8, 0u8);
    let mut num_read_groups: u32 = 1;
    // attribute key -> [val_rg0, val_rg1, ...]
    let mut attr_vals: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut attr_keys_order: Vec<String> = Vec::new();
    let mut col_idx: Option<PrimaryColIndices> = None;

    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line).map_err(SlowError::Io)?;
        if n == 0 {
            return Err(SlowError::InvalidFormat(
                "unexpected EOF while parsing SLOW5 header".into(),
            ));
        }

        let t = line.trim_end();

        if t.is_empty() {
            continue;
        }

        if let Some(rest) = t.strip_prefix('@') {
            // @attr_name\tval_rg0[\tval_rg1...]
            let mut parts = rest.splitn(2, '\t');
            let key = match parts.next() {
                Some(k) if !k.is_empty() => k.to_string(),
                _ => continue,
            };
            let vals: Vec<String> = parts
                .next()
                .map(|s| s.split('\t').map(str::to_string).collect())
                .unwrap_or_default();
            if !attr_vals.contains_key(&key) {
                attr_keys_order.push(key.clone());
            }
            attr_vals.insert(key, vals);
            continue;
        }

        if let Some(rest) = t.strip_prefix('#') {
            // Split off the first field
            let (first, remainder) = match rest.find('\t') {
                Some(i) => (&rest[..i], Some(&rest[i + 1..])),
                None => (rest, None),
            };

            match first {
                "slow5_version" => {
                    let ver = remainder.unwrap_or("0.0.0");
                    let mut it = ver.splitn(3, '.');
                    version.0 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                    version.1 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                    version.2 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                }
                "num_read_groups" => {
                    num_read_groups = remainder.and_then(|s| s.parse().ok()).unwrap_or(1);
                }
                "read_id" => {
                    // Column header line; first col is "read_id" (already stripped '#')
                    let mut cols = vec!["read_id".to_string()];
                    if let Some(r) = remainder {
                        cols.extend(r.split('\t').map(str::to_string));
                    }
                    col_idx = Some(find_primary_col_indices(&cols)?);
                    break;
                }
                _ => {
                    // Type line or unrecognised metadata -- skip
                }
            }
            continue;
        }
    }

    let col_idx = col_idx.ok_or_else(|| {
        SlowError::InvalidFormat("SLOW5 column header line (#read_id ...) not found".into())
    })?;

    let rg_count = num_read_groups.max(1) as usize;
    let mut read_groups: Vec<ReadGroup> = (0..rg_count).map(|_| ReadGroup::default()).collect();

    for key in &attr_keys_order {
        let vals = &attr_vals[key];
        for (i, rg) in read_groups.iter_mut().enumerate() {
            let val = vals.get(i).cloned().unwrap_or_else(|| ".".to_string());
            rg.attributes.insert(key.clone(), val);
        }
    }

    let header = Header {
        version,
        num_read_groups,
        record_compression: RecordCompression::None,
        signal_compression: SignalCompression::None,
        read_groups,
    };

    Ok((header, col_idx))
}

fn find_primary_col_indices(cols: &[String]) -> Result<PrimaryColIndices> {
    let find = |name: &str| -> Result<usize> {
        cols.iter().position(|c| c == name).ok_or_else(|| {
            SlowError::InvalidFormat(format!("SLOW5 column '{name}' not found in header"))
        })
    };

    Ok(PrimaryColIndices {
        read_id: find("read_id")?,
        read_group: find("read_group")?,
        digitisation: find("digitisation")?,
        offset: find("offset")?,
        range: find("range")?,
        sampling_rate: find("sampling_rate")?,
        len_raw_signal: find("len_raw_signal")?,
        raw_signal: find("raw_signal")?,
    })
}

/// Read one record from a SLOW5 text file. Returns `Ok(None)` at EOF.
pub(crate) fn read_next_record(
    reader: &mut impl BufRead,
    col_idx: &PrimaryColIndices,
) -> Result<Option<RawRecord>> {
    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line).map_err(SlowError::Io)?;
        if n == 0 {
            return Ok(None);
        }

        let t = line.trim_end();
        if t.is_empty() || t.starts_with('#') || t.starts_with('@') {
            continue;
        }

        return parse_record_line(t, col_idx).map(Some);
    }
}

fn parse_record_line(line: &str, col_idx: &PrimaryColIndices) -> Result<RawRecord> {
    let fields: Vec<&str> = line.split('\t').collect();

    let get = |idx: usize, name: &str| -> Result<&str> {
        fields.get(idx).copied().ok_or_else(|| {
            SlowError::InvalidFormat(format!(
                "SLOW5 record too short: missing field '{name}' at column {idx}"
            ))
        })
    };

    let parse_f64 = |s: &str, name: &str| -> Result<f64> {
        s.parse::<f64>()
            .map_err(|e| SlowError::InvalidFormat(format!("invalid f64 for '{name}': {e}")))
    };

    let parse_u32 = |s: &str, name: &str| -> Result<u32> {
        s.parse::<u32>()
            .map_err(|e| SlowError::InvalidFormat(format!("invalid u32 for '{name}': {e}")))
    };

    let read_id = get(col_idx.read_id, "read_id")?.to_string();
    let read_group = parse_u32(get(col_idx.read_group, "read_group")?, "read_group")?;
    let digitisation = parse_f64(get(col_idx.digitisation, "digitisation")?, "digitisation")?;
    let offset = parse_f64(get(col_idx.offset, "offset")?, "offset")?;
    let range = parse_f64(get(col_idx.range, "range")?, "range")?;
    let sampling_rate = parse_f64(
        get(col_idx.sampling_rate, "sampling_rate")?,
        "sampling_rate",
    )?;

    // len_raw_signal present in file but we re-derive from the actual parsed signal
    let _ = get(col_idx.len_raw_signal, "len_raw_signal")?;

    let signal_str = get(col_idx.raw_signal, "raw_signal")?;
    let signal_bytes: Vec<u8> = signal_str
        .split(',')
        .map(|s| {
            s.parse::<i16>()
                .map(|v| v.to_le_bytes())
                .map_err(|e| SlowError::InvalidFormat(format!("invalid i16 in raw_signal: {e}")))
        })
        .collect::<Result<Vec<[u8; 2]>>>()?
        .into_iter()
        .flatten()
        .collect();

    Ok(RawRecord {
        read_id,
        read_group,
        digitisation,
        offset,
        range,
        sampling_rate,
        signal_bytes,
        signal_compression: SignalCompression::None,
    })
}

/// Write the SLOW5 text header to `writer`.
pub(crate) fn write_header(writer: &mut impl Write, header: &Header) -> Result<()> {
    let (maj, min, pat) = header.version;
    writeln!(writer, "#slow5_version\t{maj}.{min}.{pat}")?;
    writeln!(writer, "#num_read_groups\t{}", header.num_read_groups)?;

    let all_keys: BTreeSet<&str> = header
        .read_groups
        .iter()
        .flat_map(|rg| rg.attributes.keys().map(String::as_str))
        .collect();

    for key in &all_keys {
        write!(writer, "@{key}")?;
        for rg in &header.read_groups {
            let val = rg.attributes.get(*key).map(String::as_str).unwrap_or(".");
            if val.is_empty() {
                write!(writer, "\t.")?;
            } else {
                write!(writer, "\t{val}")?;
            }
        }
        writeln!(writer)?;
    }

    writer.write_all(TYPE_LINE.as_bytes())?;
    writer.write_all(COL_LINE.as_bytes())?;
    Ok(())
}

/// Write one record to a SLOW5 text file.
pub(crate) fn write_record(writer: &mut impl Write, record: &Record) -> Result<()> {
    let n = record.raw_signal.len();
    write!(
        writer,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
        record.read_id,
        record.read_group,
        record.digitisation,
        record.offset,
        record.range,
        record.sampling_rate,
        n,
    )?;

    // Comma-separated signal
    for (i, &s) in record.raw_signal.iter().enumerate() {
        if i > 0 {
            writer.write_all(b",")?;
        }
        write!(writer, "{s}")?;
    }
    writeln!(writer)?;
    Ok(())
}
