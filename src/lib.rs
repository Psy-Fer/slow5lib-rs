//! `slow5lib` -- read and write SLOW5/BLOW5 nanopore sequencing files.
//!
//! This is an independent Rust re-implementation of
//! [hasindu2008/slow5lib](https://github.com/hasindu2008/slow5lib),
//! wire-compatible with the C version.

pub mod error;
pub mod header;
pub mod index;
pub mod indexed_reader;
pub mod reader;
pub mod record;
pub mod writer;

pub mod aux;
pub(crate) mod blow5;
pub(crate) mod compression;
pub(crate) mod slow5;

pub use aux::{AuxMeta, AuxType, AuxValue};
pub use error::{Result, SlowError};
pub use header::Header;
pub use index::Index;
pub use indexed_reader::Slow5IndexedReader;
pub use reader::Slow5Reader;
pub use record::{RawRecord, Record};
pub use writer::Slow5Writer;
