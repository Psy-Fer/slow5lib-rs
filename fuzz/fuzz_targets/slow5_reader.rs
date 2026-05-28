#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let path = format!("/tmp/slow5_fuzz_slow5_{}.slow5", std::process::id());
    if std::fs::write(&path, data).is_err() {
        return;
    }
    if let Ok(mut reader) = slow5lib::Slow5Reader::open(&path) {
        for record in reader.records() {
            let _ = record;
        }
    }
    let _ = std::fs::remove_file(&path);
});
