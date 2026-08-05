use crate::hardware::HardwareProfile;
use crate::tune::gguf::GgufHeader;
use serde::{Deserialize, Serialize};

/// Everything the solver needs to compute recommended launch parameters.
pub struct SolverInput {
    pub gguf_metadata: GgufHeader,
    pub hardware: HardwareProfile,
}

/// Solver output: llama.cpp launch parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecommendedParams {
    pub n_cpu_moe: u32,
    pub n_gpu_layers: u32,
    pub threads: u32,
}

impl RecommendedParams {
    pub fn to_cli_args(&self) -> Vec<String> {
        vec![
            "--n-cpu-moe".to_string(),
            self.n_cpu_moe.to_string(),
            "--n-gpu-layers".to_string(),
            self.n_gpu_layers.to_string(),
            "--threads".to_string(),
            self.threads.to_string(),
        ]
    }
}

/// Internal budgeting state computed after Phase 1 (quantization) sizing.
pub struct SolverState {
    pub model_size: u64,
    pub available_vram: u64,
    pub available_ram: u64,
}
