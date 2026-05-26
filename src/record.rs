use std::collections::HashMap;

use crate::Result;
use crate::aux::AuxValue;
use crate::header::SignalCompression;

/// A record whose signal is still in compressed form.
///
/// Produced by `Slow5Reader::records_raw()`. The I/O cost is paid to construct
/// this; call `decompress()` (CPU-bound) to obtain a `Record`. Keeping these
/// two steps separate allows callers to parallelise decompression with rayon's
/// `par_bridge()` while disk reads remain sequential.
#[derive(Debug)]
pub struct RawRecord {
    pub read_id: String,
    pub read_group: u32,
    pub digitisation: f64,
    pub offset: f64,
    pub range: f64,
    pub sampling_rate: f64,
    /// Raw signal bytes as read from disk.
    /// For `SignalCompression::None`: little-endian i16 samples packed tightly.
    /// For `SignalCompression::SvbZd`: a 4-byte element-count prefix followed by
    /// U32Classic-encoded zigzag-delta data.
    pub(crate) signal_bytes: Vec<u8>,
    pub(crate) signal_compression: SignalCompression,
    /// Auxiliary field values in header schema order.
    pub aux: HashMap<String, AuxValue>,
}

impl RawRecord {
    /// Decompress the raw signal, returning a fully decoded `Record`.
    ///
    /// For SvbZd: reverse zigzag-delta decode on u32 values, then U32Classic
    /// decode, then truncate to i16. For uncompressed: reinterpret bytes as i16.
    ///
    /// This is the CPU-bound half of reading a BLOW5 record.
    pub fn decompress(self) -> Result<Record> {
        let raw_signal =
            crate::compression::decompress_signal(&self.signal_bytes, self.signal_compression)?;
        Ok(Record {
            read_id: self.read_id,
            read_group: self.read_group,
            digitisation: self.digitisation,
            offset: self.offset,
            range: self.range,
            sampling_rate: self.sampling_rate,
            raw_signal,
            aux: self.aux,
        })
    }
}

/// A fully decoded SLOW5/BLOW5 record.
#[derive(Debug)]
pub struct Record {
    pub read_id: String,
    pub read_group: u32,
    pub digitisation: f64,
    pub offset: f64,
    pub range: f64,
    pub sampling_rate: f64,
    /// Decoded signal samples in ADC units.
    pub raw_signal: Vec<i16>,
    /// Auxiliary field values keyed by field name.
    pub aux: HashMap<String, AuxValue>,
}
