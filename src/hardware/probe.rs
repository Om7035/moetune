use sysinfo::System;

use super::cpu::probe_cpu;
use super::disk::{benchmark_random_read_iops, benchmark_sequential_read_mbps};
use super::gpu::probe_gpu;
use super::memory::{benchmark_bandwidth_mbps, probe_ram_gb};
use super::HardwareProfile;

pub fn probe_hardware() -> HardwareProfile {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu = probe_cpu(&sys);
    let ram_gb = probe_ram_gb(&sys);
    let ram_bandwidth_mbps = benchmark_bandwidth_mbps();
    let disk_random_read_iops = benchmark_random_read_iops();
    let disk_sequential_read_mbps = benchmark_sequential_read_mbps();
    let gpu = probe_gpu(ram_gb, cpu.is_apple_silicon);

    HardwareProfile {
        os: cpu.os,
        arch: cpu.arch,
        cpu_cores: cpu.cores,
        cpu_model: cpu.model,
        ram_gb,
        ram_bandwidth_mbps,
        disk_random_read_iops,
        disk_sequential_read_mbps,
        vram_mb: gpu.vram_mb,
        gpu_vendor: gpu.vendor,
        is_apple_silicon: cpu.is_apple_silicon,
    }
}
