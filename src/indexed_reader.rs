use std::fs::File;
use std::path::Path;

use crate::Result;
use crate::header::Header;
use crate::index::Index;
use crate::record::Record;

/// Random-access reader for indexed SLOW5/BLOW5 files.
///
/// `Send + Sync`: each `get()` call uses `read_at` (pread) which is stateless
/// and safe to call concurrently from multiple threads. Works naturally with
/// rayon parallel iterators over read ids.
///
/// ```no_run
/// # use slow5lib::Slow5IndexedReader;
/// # fn example() -> slow5lib::Result<()> {
/// let reader = Slow5IndexedReader::open("reads.blow5")?;
/// let ids: Vec<&str> = reader.read_ids().collect();
/// // use rayon::prelude::*;
/// // let records: Vec<_> = ids.par_iter().map(|id| reader.get(id)).collect();
/// # Ok(()) }
/// ```
pub struct Slow5IndexedReader {
    file: File,
    index: Index,
    header: Header,
}

// Safety: File is Send; read_at does not mutate shared state.
unsafe impl Sync for Slow5IndexedReader {}

impl Slow5IndexedReader {
    /// Open a SLOW5/BLOW5 file and load its index.
    ///
    /// Looks for a sidecar index file (`.slow5.idx` or `.blow5.idx`). If not
    /// found, builds and writes one.
    pub fn open(_path: impl AsRef<Path>) -> Result<Self> {
        todo!()
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    /// Iterate over all read ids present in the index.
    pub fn read_ids(&self) -> impl Iterator<Item = &str> {
        self.index.read_ids()
    }

    /// Fetch and decompress a single record by read id.
    ///
    /// Uses `read_at` (pread) internally -- no file cursor is modified.
    /// Safe to call concurrently from multiple threads.
    pub fn get(&self, _read_id: &str) -> Result<Record> {
        todo!()
    }
}
