use crate::Result;
use crate::error::SlowError;

/// Decompress a BLOW5 signal block: zstd then SVB16 delta+zigzag via `svb`.
pub(crate) fn decompress_signal(bytes: &[u8], len: u64) -> Result<Vec<i16>> {
    let zstd_out = zstd::decode_all(bytes).map_err(|e| SlowError::Decompression(e.to_string()))?;

    let n = len as usize;
    let signal =
        svb::decode_vbz(&zstd_out, n).map_err(|e| SlowError::Decompression(e.to_string()))?;

    Ok(signal)
}

/// Compress a signal slice: SVB16 delta+zigzag then zstd.
pub(crate) fn compress_signal(signal: &[i16]) -> Result<Vec<u8>> {
    let svb_out = svb::encode_vbz(signal);

    let zstd_out = zstd::encode_all(svb_out.as_slice(), 0)
        .map_err(|e| SlowError::Decompression(e.to_string()))?;

    Ok(zstd_out)
}
