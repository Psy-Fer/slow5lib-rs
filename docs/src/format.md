# Format reference

This page gives a brief structural overview of the SLOW5 and BLOW5 formats. For the authoritative specification, see [hasindu2008/slow5specs](https://hasindu2008.github.io/slow5specs).

## SLOW5 (text)

A SLOW5 file is a plain-text TSV with a header section followed by data lines.

### Header section

Lines beginning with `#` or `@`:

```
#slow5_version   0.2.0
#num_read_groups 1
@<key>           <value>        (read group 0 attributes)
#<type_row>                     (column types)
#read_id  read_group  ...       (column names)
```

The `@` lines are read group attributes (free-form key-value strings). The two `#` lines before the first data line are the type row and name row; they define the schema for auxiliary fields (columns after `raw_signal`).

### Data lines

One tab-separated line per read. The first eight columns are primary fields:

```
read_id  read_group  digitisation  offset  range  sampling_rate  len_raw_signal  raw_signal  [aux...]
```

`raw_signal` is a comma-separated list of i16 values. Auxiliary fields follow, in the order declared by the header. Missing values are represented as `.`.

## BLOW5 (binary)

A BLOW5 file has three sections: a fixed-size binary header, an ASCII header section (the same key-value data as SLOW5), and a sequence of binary record frames.

### Binary header (15 bytes)

| Offset | Size | Field |
|---|---|---|
| 0 | 5 | Magic: `\x89BLOW` |
| 5 | 1 | Major version |
| 6 | 1 | Minor version |
| 7 | 1 | Patch version |
| 8 | 1 | Record compression byte (0=None, 1=Zlib, 2=Zstd) |
| 9 | 1 | Signal compression byte (0=None, 1=SvbZd, 2=ExZd) -- version >= 0.2.0 |
| 10 | 4 | ASCII header length (u32 LE) |
| 14 | 1 | Reserved |

### ASCII header section

The bytes immediately following the binary header are the SLOW5-format header text (version line, read group attributes, type row, name row), terminated by a newline.

### Record frames

Each record frame:

| Size | Field |
|---|---|
| 8 bytes | Record size (u64 LE) -- byte count of the compressed record payload |
| N bytes | Compressed record payload |

The payload, after decompression, contains all primary and auxiliary fields in a binary layout. Signal bytes come at the end; for SVB-ZD, this is `[n: u32 le][SVB data...]`. For ex-zd, the signal bytes are a self-describing frame with no separate length prefix: `[version: u8][nin: u64 le][q: u8][ex-zd payload...]`.

### EOF marker

The last 8 bytes of the file are `\xff\xff\xff\xff\xff\xff\xff\xff` (eight 0xFF bytes). A reader that encounters this pattern in place of a record size treats it as end-of-file.

## Index file

The index file (`.blow5.idx` or `.slow5.idx`) is a binary file mapping read IDs to byte offsets. For BLOW5, the offset points to the start of the record frame (the 8-byte size field). For SLOW5, it points to the start of the data line.

Index files are written by `Slow5IndexedReader::open()` when the index is absent, and by slow5tools when it builds an index. The format matches the C library's index wire format.
