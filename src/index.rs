use std::collections::HashMap;

/// In-memory index over a `.slow5.idx` or `.blow5.idx` file.
///
/// Maps each `read_id` to the byte offset and length of its record in the
/// data file, enabling random access via `Slow5IndexedReader::get()`.
#[derive(Debug)]
pub struct Index {
    /// read_id -> (byte offset, byte length) in the data file.
    pub(crate) entries: HashMap<String, IndexEntry>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct IndexEntry {
    pub offset: u64,
    pub length: u64,
}

impl Index {
    pub fn read_ids(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub(crate) fn get(&self, read_id: &str) -> Option<IndexEntry> {
        self.entries.get(read_id).copied()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
