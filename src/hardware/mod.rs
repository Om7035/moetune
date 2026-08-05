mod cpu;
mod disk;
mod gpu;
mod memory;
mod probe;

pub use probe::probe_hardware;
pub use disk::cleanup_bench_file;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub os: String,
    pub arch: String,
    pub cpu_cores: u16,
    pub cpu_model: String,

    pub ram_gb: u16,
    pub ram_bandwidth_mbps: u64,

    pub disk_random_read_iops: u64,
    pub disk_sequential_read_mbps: u64,

    pub vram_mb: u64,
    pub gpu_vendor: String,

    pub is_apple_silicon: bool,
}
