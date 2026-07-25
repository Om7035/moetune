use sysinfo::System;

pub struct CpuInfo {
    pub cores: u16,
    pub model: String,
    pub arch: String,
    pub os: String,
    pub is_apple_silicon: bool,
}

pub fn probe_cpu(sys: &System) -> CpuInfo {
    let cores = sys.cpus().len() as u16;
    let model = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let arch = std::env::consts::ARCH.to_string();
    let os = std::env::consts::OS.to_string();
    let is_apple_silicon = arch == "aarch64" && os == "macos";

    CpuInfo {
        cores,
        model,
        arch,
        os,
        is_apple_silicon,
    }
}
