use std::collections::HashMap;

/// File-level header and per-read-group attributes parsed from a SLOW5/BLOW5 file.
#[derive(Debug, Clone)]
pub struct Header {
    /// File version string (e.g. "0.1.0").
    pub version: String,
    /// Number of read groups declared in the header.
    pub num_read_groups: u32,
    /// Per-read-group attribute maps. Index corresponds to read group id.
    pub read_groups: Vec<ReadGroup>,
}

/// Key/value attributes for a single read group.
#[derive(Debug, Clone, Default)]
pub struct ReadGroup {
    pub attributes: HashMap<String, String>,
}
