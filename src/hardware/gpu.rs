pub struct GpuInfo {
    pub vram_mb: u64,
    pub vendor: String,
}

pub fn probe_gpu(ram_gb: u16, is_apple_silicon: bool) -> GpuInfo {
    if is_apple_silicon {
        // Unified memory: treat RAM as VRAM.
        return GpuInfo {
            vram_mb: ram_gb as u64 * 1024,
            vendor: "apple".to_string(),
        };
    }

    if let Some(vram_mb) = probe_nvidia() {
        return GpuInfo {
            vram_mb,
            vendor: "nvidia".to_string(),
        };
    }

    GpuInfo {
        vram_mb: 0,
        vendor: "none".to_string(),
    }
}

/// Shells out to `nvidia-smi` for VRAM size; returns None if unavailable.
fn probe_nvidia() -> Option<u64> {
    let output = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=memory.total", "--format=csv,noheader,nounits"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next()?.trim().parse::<u64>().ok()
}
