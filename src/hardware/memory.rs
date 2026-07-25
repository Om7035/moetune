use std::time::Instant;
use sysinfo::System;

pub fn probe_ram_gb(sys: &System) -> u16 {
    let bytes = sys.total_memory();
    (bytes / 1024 / 1024 / 1024) as u16
}

/// Measures approximate memcpy bandwidth in MB/s using a 64MB buffer.
pub fn benchmark_bandwidth_mbps() -> u64 {
    let size = 64 * 1024 * 1024; // 64MB
    let src = vec![0xABu8; size];
    let mut dst = vec![0u8; size];

    let start = Instant::now();
    dst.copy_from_slice(&src);
    let elapsed = start.elapsed();

    let secs = elapsed.as_secs_f64().max(0.001);
    let mb = size as f64 / 1024.0 / 1024.0;
    (mb / secs) as u64
}
