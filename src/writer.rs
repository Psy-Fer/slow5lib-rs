use std::path::Path;

use crate::Result;
use crate::header::Header;
use crate::record::Record;

/// Sequential writer for SLOW5/BLOW5 files.
///
/// For high-throughput writing, compress records in parallel (via rayon) and
/// pass the compressed bytes to the writer in order. The writer itself is
/// single-threaded -- it owns the file cursor.
pub struct Slow5Writer {
    // inner: BufWriter<File>,
    // header: Header,
}

impl Slow5Writer {
    /// Create a new SLOW5/BLOW5 file and write the header.
    pub fn create(_path: impl AsRef<Path>, _header: Header) -> Result<Self> {
        todo!()
    }

    /// Write a single record.
    pub fn write(&mut self, _record: &Record) -> Result<()> {
        todo!()
    }

    /// Flush and close the file.
    pub fn finish(self) -> Result<()> {
        todo!()
    }
}
