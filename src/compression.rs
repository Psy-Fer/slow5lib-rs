use crate::Result;
use crate::error::SlowError;
use crate::header::SignalCompression;

/// Decompress a BLOW5 signal field.
///
/// Dispatches on the compression method declared in the file header. For SvbZd,
/// the format is a 4-byte little-endian element count prefix followed by
/// U32Classic-encoded zigzag-delta data -- compatible with the Lemire C
/// streamvbyte library, NOT the ONT VBZ/SVB16 format.
pub(crate) fn decompress_signal(bytes: &[u8], method: SignalCompression) -> Result<Vec<i16>> {
    match method {
        SignalCompression::None => decompress_signal_none(bytes),
        SignalCompression::SvbZd => decompress_signal_svb_zd(bytes),
    }
}

/// Decompress a BLOW5 record buffer using zstd.
pub(crate) fn decompress_record(bytes: &[u8]) -> Result<Vec<u8>> {
    zstd::decode_all(bytes).map_err(|e| SlowError::Decompression(e.to_string()))
}

/// Compress a BLOW5 record buffer using zstd at level 1 (matching the C library default).
pub(crate) fn compress_record(bytes: &[u8]) -> Result<Vec<u8>> {
    zstd::encode_all(bytes, 1).map_err(|e| SlowError::Decompression(e.to_string()))
}

/// Interpret raw bytes as packed little-endian i16 samples.
fn decompress_signal_none(bytes: &[u8]) -> Result<Vec<i16>> {
    if !bytes.len().is_multiple_of(2) {
        return Err(SlowError::Decompression(format!(
            "uncompressed signal byte count {} is not a multiple of 2",
            bytes.len()
        )));
    }
    Ok(bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect())
}

/// Decompress slow5 SVB-ZD signal data.
///
/// Wire format: `[n: u32 le][U32Classic(zigzag_delta(widen_i16_to_i32(samples)))]`
///
/// The C slow5lib vendored streamvbyte uses the same U32Classic wire layout as
/// Lemire's reference library, so `svb::u32::U32Classic` decodes it correctly.
fn decompress_signal_svb_zd(data: &[u8]) -> Result<Vec<i16>> {
    if data.len() < 4 {
        return Err(SlowError::Decompression(
            "SVB-ZD data shorter than 4-byte length prefix".into(),
        ));
    }

    let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;

    let u32_vals = svb::u32::U32Classic
        .decode(&data[4..], n)
        .map_err(|e| SlowError::Decompression(e.to_string()))?;

    // Reverse zigzag-delta: u32 -> i32 delta -> i32 original -> i16
    let mut signal = Vec::with_capacity(n);
    let mut prev: i32 = 0;
    for &encoded in &u32_vals {
        let delta = zigzag_decode_i32(encoded);
        let value = prev.wrapping_add(delta);
        prev = value;
        signal.push(value as i16);
    }

    Ok(signal)
}

/// Compress signal samples using slow5 SVB-ZD.
pub(crate) fn compress_signal_svb_zd(samples: &[i16]) -> Result<Vec<u8>> {
    let n = samples.len();

    // Delta encode, then zigzag encode i32 -> u32
    let mut encoded = Vec::with_capacity(n);
    let mut prev: i32 = 0;
    for &s in samples {
        let value = s as i32;
        let delta = value.wrapping_sub(prev);
        prev = value;
        encoded.push(zigzag_encode_i32(delta));
    }

    let svb_bytes = svb::u32::U32Classic.encode(&encoded);

    // Prepend 4-byte element count
    let mut out = Vec::with_capacity(4 + svb_bytes.len());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&svb_bytes);
    Ok(out)
}

fn zigzag_decode_i32(n: u32) -> i32 {
    ((n >> 1) as i32) ^ -((n & 1) as i32)
}

fn zigzag_encode_i32(n: i32) -> u32 {
    ((n << 1) ^ (n >> 31)) as u32
}
