use serde::Serialize;

use crate::hardware::HardwareProfile;

/// Drops free-text/model-string fields that could fingerprint a specific
/// machine, keeping only the coarse specs rules are matched against.
#[derive(Debug, Serialize)]
pub struct AnonymizedProfile {
    pub os: String,
    pub arch: String,
    pub cpu_cores: u16,
    pub ram_gb: u16,
    pub ram_bandwidth_mbps: u64,
    pub disk_random_read_iops: u64,
    pub disk_sequential_read_mbps: u64,
    pub vram_mb: u64,
    pub gpu_vendor: String,
    pub is_apple_silicon: bool,
}

pub fn anonymize(profile: &HardwareProfile) -> AnonymizedProfile {
    AnonymizedProfile {
        os: profile.os.clone(),
        arch: profile.arch.clone(),
        cpu_cores: profile.cpu_cores,
        ram_gb: profile.ram_gb,
        ram_bandwidth_mbps: profile.ram_bandwidth_mbps,
        disk_random_read_iops: profile.disk_random_read_iops,
        disk_sequential_read_mbps: profile.disk_sequential_read_mbps,
        vram_mb: profile.vram_mb,
        gpu_vendor: profile.gpu_vendor.clone(),
        is_apple_silicon: profile.is_apple_silicon,
    }
}
