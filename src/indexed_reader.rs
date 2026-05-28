use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};
use std::path::Path;

use crate::Result;
use crate::error::SlowError;
use crate::header::{Header, RecordCompression};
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

// Safety: File is Send; read_at (pread) does not mutate shared file-descriptor state.
// This is only correct on Unix where read_at is backed by pread(2).
// On Windows, seek_read is not concurrency-safe; the Sync impl would need revision.
unsafe impl Sync for Slow5IndexedReader {}

impl Slow5IndexedReader {
    /// Open a BLOW5 file and load (or build) its sidecar index.
    ///
    /// Looks for `<path>.idx` next to the data file. If not found, scans the
    /// file sequentially to build the index, then writes it to disk so future
    /// opens are fast. Index write failures are non-fatal (a warning is printed
    /// to stderr).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use slow5lib::Slow5IndexedReader;
    ///
    /// # fn example() -> slow5lib::Result<()> {
    /// // On first open, builds and caches the index sidecar.
    /// // On subsequent opens, loads the cached index from disk.
    /// let reader = Slow5IndexedReader::open("reads.blow5")?;
    /// println!("{} reads available", reader.read_ids().count());
    /// # Ok(()) }
    /// ```
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "blow5" {
            return Err(SlowError::InvalidFormat(format!(
                "unrecognised extension '.{ext}': expected '.blow5'"
            )));
        }

        // Parse file header
        let mut buf_reader = BufReader::new(File::open(path)?);
        let header = crate::blow5::parse_header(&mut buf_reader)?;
        let start_rec_offset = buf_reader.stream_position().map_err(SlowError::Io)?;

        // Recover the File from the BufReader (discards the read-ahead buffer)
        let mut file = buf_reader.into_inner();

        // Index sidecar: "reads.blow5" -> "reads.blow5.idx"
        let idx_path = {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| SlowError::InvalidFormat("path has no file name".into()))?;
            path.with_file_name(format!("{name}.idx"))
        };

        let index = if idx_path.exists() {
            Index::read_from_path(&idx_path, header.version)?
        } else {
            // Build index by scanning the file from the first record
            file.seek(SeekFrom::Start(start_rec_offset))
                .map_err(SlowError::Io)?;
            let index =
                Index::build_from_reader(&mut file, header.record_compression, start_rec_offset)?;
            if let Err(e) = index.write_to_path(&idx_path, header.version) {
                eprintln!("slow5lib: warning: failed to write index to {idx_path:?}: {e}");
            }
            index
        };

        Ok(Self {
            file,
            index,
            header,
        })
    }

    /// Returns the parsed file header.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use slow5lib::Slow5IndexedReader;
    ///
    /// # fn example() -> slow5lib::Result<()> {
    /// let reader = Slow5IndexedReader::open("reads.blow5")?;
    /// let h = reader.header();
    /// println!("version {}.{}.{}", h.version.0, h.version.1, h.version.2);
    /// # Ok(()) }
    /// ```
    pub fn header(&self) -> &Header {
        &self.header
    }

    /// Iterator over all read ids present in the index.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use slow5lib::Slow5IndexedReader;
    ///
    /// # fn example() -> slow5lib::Result<()> {
    /// let reader = Slow5IndexedReader::open("reads.blow5")?;
    /// let ids: Vec<&str> = reader.read_ids().collect();
    /// println!("{} reads", ids.len());
    /// # Ok(()) }
    /// ```
    pub fn read_ids(&self) -> impl Iterator<Item = &str> {
        self.index.read_ids()
    }

    /// Fetch and decompress a single record by read id.
    ///
    /// Uses `read_at` (pread) internally -- no file cursor is modified.
    /// Safe to call concurrently from multiple threads.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use slow5lib::Slow5IndexedReader;
    ///
    /// # fn example() -> slow5lib::Result<()> {
    /// let reader = Slow5IndexedReader::open("reads.blow5")?;
    /// let rec = reader.get("50abece6-9476-46be-a86f-d48cc3fddeb6")?;
    /// println!("{} samples", rec.raw_signal.len());
    /// # Ok(()) }
    /// ```
    pub fn get(&self, read_id: &str) -> Result<Record> {
        let entry = self
            .index
            .get(read_id)
            .ok_or_else(|| SlowError::NotFound(read_id.to_string()))?;

        // entry.offset -> start of [record_size: u64 le]
        // entry.size   -> 8 + record_size
        let mut buf = vec![0u8; entry.size as usize];
        read_exact_at(&self.file, &mut buf, entry.offset)?;

        // First 8 bytes are the record_size field; rest is the compressed record
        let record_bytes = &buf[8..];

        let decompressed = match self.header.record_compression {
            RecordCompression::None => record_bytes.to_vec(),
            RecordCompression::Zstd => crate::compression::decompress_record_zstd(record_bytes)?,
            RecordCompression::Zlib => crate::compression::decompress_record_zlib(record_bytes)?,
        };

        crate::reader::parse_raw_record(
            &decompressed,
            self.header.signal_compression,
            &self.header.aux_meta,
        )?
        .decompress()
    }
}

/// Read exactly `buf.len()` bytes from `file` starting at `offset`, without
/// modifying the file's position cursor.
fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(buf, offset).map_err(SlowError::Io)
    }
    #[cfg(not(unix))]
    {
        let _ = (file, buf, offset);
        Err(SlowError::InvalidFormat(
            "indexed random access is not yet supported on this platform".into(),
        ))
    }
}
