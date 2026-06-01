/// Indexed random access benchmarks.
///
/// `Slow5IndexedReader::get()` uses pread(2) to fetch one record at a time
/// without touching the file cursor. Benchmarks cover:
///   - single-get latency (one pread + decompress per iteration)
///   - all-reads throughput from the five-read test files
///   - single-get latency from the large file (longer read_id search in index)
///   - all-reads throughput from the large file
///
/// Run:
///   cargo bench --bench indexed
///   cargo bench --bench indexed -- indexed_single_get
use std::time::{Duration, Instant};

use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};
use slow5lib::Slow5IndexedReader;

const FIVE_READS_ZSTD: &str = "tests/data/five_reads.blow5";
const FIVE_READS_SLOW5: &str = "tests/data/five_reads.slow5";
const SMALL_BLOW5: &str = "tests/data/small.blow5";

const READ1_ID: &str = "50abece6-9476-46be-a86f-d48cc3fddeb6";

/// Single-get latency: one `get()` call per iteration.
///
/// The reader is opened once before the loop so the index is warm.
/// Exercises: index lookup + pread + decompress.
fn bench_indexed_single_get(c: &mut Criterion) {
    let mut group = c.benchmark_group("indexed_single_get");

    let blow5 = Slow5IndexedReader::open(FIVE_READS_ZSTD).expect("open blow5");
    group.bench_function("blow5_zstd_svbzd", |b| {
        b.iter(|| {
            let rec = blow5.get(black_box(READ1_ID)).expect("get");
            black_box(rec.raw_signal.len())
        });
    });

    let slow5 = Slow5IndexedReader::open(FIVE_READS_SLOW5).expect("open slow5");
    group.bench_function("slow5_text", |b| {
        b.iter(|| {
            let rec = slow5.get(black_box(READ1_ID)).expect("get");
            black_box(rec.raw_signal.len())
        });
    });

    group.finish();
}

/// Fetch all five reads via `get()` in a single benchmark iteration.
///
/// Compares BLOW5 and SLOW5 indexed access on the same data.
fn bench_indexed_all_five(c: &mut Criterion) {
    let mut group = c.benchmark_group("indexed_all_five_reads");

    let blow5 = Slow5IndexedReader::open(FIVE_READS_ZSTD).expect("open blow5");
    let ids_blow5: Vec<String> = blow5.read_ids().map(str::to_string).collect();

    group.bench_function("blow5_zstd_svbzd", |b| {
        b.iter(|| {
            let mut total = 0usize;
            for id in &ids_blow5 {
                total += blow5.get(id).expect("get").raw_signal.len();
            }
            black_box(total)
        });
    });

    let slow5 = Slow5IndexedReader::open(FIVE_READS_SLOW5).expect("open slow5");
    let ids_slow5: Vec<String> = slow5.read_ids().map(str::to_string).collect();

    group.bench_function("slow5_text", |b| {
        b.iter(|| {
            let mut total = 0usize;
            for id in &ids_slow5 {
                total += slow5.get(id).expect("get").raw_signal.len();
            }
            black_box(total)
        });
    });

    group.finish();
}

/// Latency for a single `get()` from the large BLOW5 file.
///
/// The index holds thousands of entries; this measures the cost of an
/// individual random read when the index is fully resident in memory.
fn bench_indexed_large_single_get(c: &mut Criterion) {
    let reader = Slow5IndexedReader::open(SMALL_BLOW5).expect("open small.blow5");
    let first_id: String = reader
        .read_ids()
        .next()
        .expect("at least one read")
        .to_string();

    let mut group = c.benchmark_group("indexed_large");

    group.bench_function("single_get", |b| {
        b.iter(|| {
            let rec = reader.get(black_box(first_id.as_str())).expect("get");
            black_box(rec.raw_signal.len())
        });
    });

    group.finish();
}

/// Throughput when fetching every read from the large BLOW5 file via indexed access.
///
/// Uses fewer samples due to the large per-iteration cost.
fn bench_indexed_large_all_reads(c: &mut Criterion) {
    let reader = Slow5IndexedReader::open(SMALL_BLOW5).expect("open small.blow5");
    let ids: Vec<String> = reader.read_ids().map(str::to_string).collect();

    let mut group = c.benchmark_group("indexed_large_all_reads");
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(120));
    group.throughput(Throughput::Elements(ids.len() as u64));

    group.bench_function("blow5_zstd_svbzd", |b| {
        b.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let t0 = Instant::now();
                let mut samples = 0usize;
                for id in &ids {
                    samples += reader.get(id).expect("get").raw_signal.len();
                }
                total += t0.elapsed();
                black_box(samples);
            }
            total
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_indexed_single_get,
    bench_indexed_all_five,
    bench_indexed_large_single_get,
    bench_indexed_large_all_reads,
);
criterion_main!(benches);
