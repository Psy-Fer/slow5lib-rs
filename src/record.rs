use crate::Result;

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
    pub len_raw_signal: u64,
    /// Compressed signal bytes (zstd block containing SVB16 delta-zigzag data).
    pub(crate) signal_bytes: Vec<u8>,
}

impl RawRecord {
    /// Decompress the raw signal, returning a fully decoded `Record`.
    ///
    /// Performs zstd block decompression followed by SVB16 delta+zigzag decode
    /// via the `svb` crate. This is the CPU-bound half of reading a BLOW5 record.
    pub fn decompress(self) -> Result<Record> {
        let signal =
            crate::compression::decompress_signal(&self.signal_bytes, self.len_raw_signal)?;
        Ok(Record {
            read_id: self.read_id,
            read_group: self.read_group,
            digitisation: self.digitisation,
            offset: self.offset,
            range: self.range,
            sampling_rate: self.sampling_rate,
            raw_signal: signal,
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
}
