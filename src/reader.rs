use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::Result;
use crate::header::Header;
use crate::record::{RawRecord, Record};

/// Sequential reader for SLOW5 (text) and BLOW5 (binary) files.
///
/// Not `Sync` -- owns a cursor over the file. For parallel decompression,
/// bridge the raw record iterator into rayon:
///
/// ```no_run
/// # use slow5lib::Slow5Reader;
/// # fn example() -> slow5lib::Result<()> {
/// # let mut reader = Slow5Reader::open("reads.blow5")?;
/// // Sequential
/// for record in reader.records() { let _r = record?; }
///
/// // Parallel decompression with rayon
/// // use rayon::prelude::*;
/// // reader.records_raw().par_bridge().map(|r| r?.decompress()).for_each(|_r| { });
/// # Ok(()) }
/// ```
pub struct Slow5Reader {
    inner: BufReader<File>,
    header: Header,
}

impl Slow5Reader {
    /// Open a SLOW5 or BLOW5 file for sequential reading.
    pub fn open(_path: impl AsRef<Path>) -> Result<Self> {
        todo!()
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    /// Iterate over records without decompressing the signal.
    ///
    /// Each call to `next()` performs only I/O, reading compressed bytes off
    /// disk. Call `RawRecord::decompress()` to pay the CPU cost. This split
    /// lets callers use `par_bridge()` to decompress in parallel while keeping
    /// reads sequential.
    pub fn records_raw(&mut self) -> impl Iterator<Item = Result<RawRecord>> + '_ {
        todo!();
        #[allow(unreachable_code)]
        std::iter::empty::<Result<RawRecord>>()
    }

    /// Iterate over fully decoded records.
    ///
    /// Equivalent to `records_raw().map(|r| r?.decompress())`. Single-threaded.
    /// For high-throughput parallel decompression, use `records_raw()` with
    /// rayon's `par_bridge()` instead.
    pub fn records(&mut self) -> impl Iterator<Item = Result<Record>> + '_ {
        self.records_raw()
            .map(|r| r.and_then(RawRecord::decompress))
    }
}

#[cfg(feature = "rayon")]
impl Slow5Reader {
    /// Parallel-decompress iterator using rayon's thread pool.
    ///
    /// Disk reads remain sequential (one thread); decompression is distributed
    /// across the rayon pool. The disk is the ceiling: adding threads keeps it
    /// saturated rather than waiting on a single-core decompression bottleneck.
    pub fn par_records(
        &mut self,
    ) -> impl rayon::iter::ParallelIterator<Item = Result<Record>> + '_ {
        use rayon::iter::{ParallelBridge, ParallelIterator};
        self.records_raw()
            .par_bridge()
            .map(|r| r.and_then(RawRecord::decompress))
    }
}
