#![no_main]

use libfuzzer_sys::fuzz_target;

// Maximum number of samples to attempt decoding.
// Prevents libfuzzer workers from hitting OOM on adversarial n values.
const MAX_SAMPLES: usize = 1_000_000;

fuzz_target!(|data: &[u8]| {
    if data.len() < 4 {
        return;
    }
    let n = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    if n > MAX_SAMPLES {
        return;
    }
    // Wire format: [n: u32 le][U32Classic(zigzag_delta(samples))]
    // decode_svbzd_fused must not panic on arbitrary trailing bytes.
    let _ = svb::decode_svbzd_fused(&data[4..], n);
});
