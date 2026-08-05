pub mod expert_routing;
pub mod kv_cache;
pub mod layer_allocation;
pub mod quantization;
pub mod thread_pool;
pub mod types;

use anyhow::Result;

use crate::hardware::HardwareProfile;
use crate::tune::gguf::GgufHeader;
use types::RecommendedParams;

/// Computes optimal `--n-cpu-moe`, `--n-gpu-layers`, `--threads` for the given model and hardware.
pub fn compute_optimal_params(
    _gguf: &GgufHeader,
    _hardware: &HardwareProfile,
) -> Result<RecommendedParams> {
    todo!("wired up in Task Group B/C: Phase 1-4 solver")
}
