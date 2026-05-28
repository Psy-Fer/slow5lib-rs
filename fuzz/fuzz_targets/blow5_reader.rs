#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Write fuzz bytes to a per-process temp path so parallel workers don't collide.
    let path = format!("/tmp/slow5_fuzz_blow5_{}.blow5", std::process::id());
    if std::fs::write(&path, data).is_err() {
        return;
    }
    if let Ok(mut reader) = slow5lib::Slow5Reader::open(&path) {
        for record in reader.records() {
            // Consume the record to exercise decompression and aux decode.
            // Only the absence of panics matters; errors are fine.
            let _ = record;
        }
    }
    let _ = std::fs::remove_file(&path);
});
