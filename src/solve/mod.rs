pub mod expert_routing;
pub mod kv_cache;
pub mod layer_allocation;
pub mod quantization;
pub mod thread_pool;
pub mod types;

use anyhow::{bail, Result};

use crate::hardware::HardwareProfile;
use crate::tune::gguf::GgufHeader;
use types::RecommendedParams;
use quantization::{QuantizationType, model_size_bytes};
use layer_allocation::calculate_max_gpu_layers;
use expert_routing::calculate_n_cpu_moe;
use thread_pool::calculate_optimal_threads;

/// Parse quantization string from GGUF metadata into QuantizationType enum.
/// Falls back to Q8_0 (worst case) if unknown.
fn parse_quantization(quantization_str: &str) -> QuantizationType {
    match quantization_str.to_uppercase().as_str() {
        "Q4_0" => QuantizationType::Q4_0,
        "Q5_K" => QuantizationType::Q5_K,
        "Q6_K" => QuantizationType::Q6_K,
        "Q8_0" => QuantizationType::Q8_0,
        _ => QuantizationType::Unknown,
    }
}

/// Computes optimal `--n-cpu-moe`, `--n-gpu-layers`, `--threads` for the given model and hardware.
///
/// Orchestrates all four phases:
/// 1. Quantization: Model size calculation
/// 2. Layer allocation: GPU layer offloading
/// 3. Expert routing: CPU MoE layer budget
/// 4. Thread pool: Optimal thread count
pub fn compute_optimal_params(
    gguf: &GgufHeader,
    hardware: &HardwareProfile,
) -> Result<RecommendedParams> {
    // Phase 1: Parse quantization and compute model size
    let qtype = parse_quantization(&gguf.quantization);
    let model_size = model_size_bytes(gguf.param_count, qtype);

    // Phase 2: Calculate max GPU layers
    let n_gpu_layers = calculate_max_gpu_layers(model_size, hardware.vram_mb as u32, gguf.layer_count);

    // Calculate GPU model size for Phase 3
    let gpu_model_size = if gguf.layer_count > 0 {
        (model_size / (gguf.layer_count as u64)) * (n_gpu_layers as u64)
    } else {
        0
    };

    // Phase 3: Calculate CPU MoE layers
    let n_cpu_moe = calculate_n_cpu_moe(
        gguf.param_count,
        gguf.layer_count,
        gpu_model_size,
        hardware.ram_gb as u32 * 1000, // Convert GB to MB
    );

    // Phase 4: Calculate optimal thread count
    let threads = calculate_optimal_threads(hardware.cpu_cores as u32, hardware.ram_gb as u32);

    // Error handling: if neither GPU nor CPU can take layers, hardware is insufficient
    if n_gpu_layers == 0 && n_cpu_moe == 0 {
        bail!("Model too large for available hardware (no GPU layers and no CPU MoE budget)");
    }

    Ok(RecommendedParams {
        n_cpu_moe,
        n_gpu_layers,
        threads,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_quantization_q4_0() {
        assert_eq!(parse_quantization("Q4_0"), QuantizationType::Q4_0);
    }

    #[test]
    fn test_parse_quantization_lowercase() {
        assert_eq!(parse_quantization("q4_0"), QuantizationType::Q4_0);
    }

    #[test]
    fn test_parse_quantization_unknown() {
        assert_eq!(parse_quantization("UNKNOWN"), QuantizationType::Unknown);
    }

    #[test]
    fn test_synthetic_7b_model() {
        // Synthetic: 7B model (Q4_0), 16GB RAM, 4GB VRAM, 8-core CPU
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q4_0".to_string(),
        };

        let hardware = HardwareProfile {
            os: "Linux".to_string(),
            arch: "x86_64".to_string(),
            cpu_cores: 8,
            cpu_model: "Test CPU".to_string(),
            ram_gb: 16,
            ram_bandwidth_mbps: 60_000,
            disk_random_read_iops: 100_000,
            disk_sequential_read_mbps: 500,
            vram_mb: 4_000,
            gpu_vendor: "NVIDIA".to_string(),
            is_apple_silicon: false,
        };

        let result = compute_optimal_params(&gguf, &hardware).expect("should compute params");

        // Should have reasonable values
        assert!(result.n_gpu_layers <= 32, "GPU layers within model");
        assert!(result.n_cpu_moe <= 32, "CPU MoE within model");
        assert!(result.threads > 0 && result.threads <= 8, "threads valid");
    }

    #[test]
    fn test_model_too_large_error() {
        // Edge case: massive model, tiny hardware
        let gguf = GgufHeader {
            param_count: 700_000_000_000, // 700B parameters
            layer_count: 80,
            expert_count: 1,
            quantization: "Q8_0".to_string(),
        };

        let hardware = HardwareProfile {
            os: "Linux".to_string(),
            arch: "x86_64".to_string(),
            cpu_cores: 2,
            cpu_model: "Test CPU".to_string(),
            ram_gb: 2,
            ram_bandwidth_mbps: 15_000,
            disk_random_read_iops: 10_000,
            disk_sequential_read_mbps: 100,
            vram_mb: 256, // 256 MB VRAM
            gpu_vendor: "None".to_string(),
            is_apple_silicon: false,
        };

        let result = compute_optimal_params(&gguf, &hardware);
        assert!(result.is_err(), "should fail for model too large");
    }
}
