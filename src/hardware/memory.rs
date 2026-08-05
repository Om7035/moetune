use std::time::Instant;
use sysinfo::System;

pub fn probe_ram_gb(sys: &System) -> u16 {
    let bytes = sys.total_memory();
    (bytes / 1024 / 1024 / 1024) as u16
}

/// Measures memory bandwidth in MB/s using a triad benchmark over a large buffer.
/// Repeats 5 times and returns the median to reduce noise from cache warmth.
pub fn benchmark_bandwidth_mbps() -> u64 {
    const BUFFER_SIZE: usize = 256 * 1024 * 1024; // 256 MB, well beyond L3 cache
    const NUM_RUNS: usize = 5;

    let mut results = Vec::with_capacity(NUM_RUNS);

    for _ in 0..NUM_RUNS {
        let a = vec![1.0f64; BUFFER_SIZE / 8];
        let b = vec![2.0f64; BUFFER_SIZE / 8];
        let mut c = vec![0.0f64; BUFFER_SIZE / 8];

        let start = Instant::now();
        triad_benchmark(&a, &b, &mut c);
        let elapsed = start.elapsed();

        let secs = elapsed.as_secs_f64();

        // Triad: 3 operations per iteration (2 reads + 1 write)
        // Each f64 is 8 bytes: 3 * 8 = 24 bytes per iteration
        let bytes_per_iter = 24.0;
        let total_bytes = (a.len() as f64) * bytes_per_iter;
        let mb = total_bytes / 1024.0 / 1024.0;
        let mbps = (mb / secs).max(1.0) as u64;

        results.push(mbps);
    }

    // Return median to reduce noise
    results.sort_unstable();
    results[results.len() / 2]
}

#[inline(never)]
fn triad_benchmark(a: &[f64], b: &[f64], c: &mut [f64]) {
    for i in 0..a.len() {
        c[i] = std::hint::black_box(a[i] + b[i]) * 1.5;
    }
}
