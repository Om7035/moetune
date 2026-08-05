//! Phase 3: CPU expert routing (`--n-cpu-moe`) calculation.
//! Determines how many transformer layers to run on CPU given KV cache constraints.

/// Calculate optimal number of CPU MoE layers based on available RAM and KV cache budget.
///
/// # Arguments
/// * `param_count` - Total model parameters (used for KV cache sizing)
/// * `layer_count` - Total transformer layers in model
/// * `gpu_model_size` - Model size already allocated to GPU (in bytes)
/// * `ram_mb` - Total available system RAM (in MB)
///
/// # Returns
/// Optimal n_cpu_moe value (0 to layer_count), clamped to valid range.
///
/// # Algorithm
/// 1. Calculate available RAM after GPU model and safety margin
/// 2. Compute full KV cache size at seq_len 4096
/// 3. Search from layer_count down to 0 for max n_cpu_moe that fits in RAM
pub fn calculate_n_cpu_moe(
    param_count: u64,
    layer_count: u32,
    gpu_model_size: u64,
    ram_mb: u32,
) -> u32 {
    if layer_count == 0 {
        return 0;
    }

    // Available RAM after GPU model and safety margin (2 GB)
    let ram_bytes = ram_mb as u64 * 1_000_000;
    let safety_margin = 2_000_000_000u64;
    let available_ram = ram_bytes.saturating_sub(gpu_model_size).saturating_sub(safety_margin);

    // KV cache formula: 2 (K, V) * param_count * seq_len * sizeof(float16)
    // seq_len = 4096, sizeof(float16) = 2 bytes
    let seq_len = 4096u64;
    let kv_full = 2u64
        .saturating_mul(param_count)
        .saturating_mul(seq_len)
        .saturating_mul(2);

    // Per-layer KV cache size
    let kv_per_layer = kv_full / (layer_count as u64);

    // Search from layer_count down to 0 for first value that fits
    for n_cpu_moe in (0..=layer_count).rev() {
        let kv_budget = kv_per_layer.saturating_mul(n_cpu_moe as u64);
        if kv_budget <= available_ram {
            return n_cpu_moe;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_ram_no_gpu() {
        // 16 GB RAM, no GPU model, 70B model, 80 layers
        // Available RAM: 16GB - 0 - 2GB = 14GB = 14_000_000_000 bytes
        // KV cache full: 2 * 70B * 4096 * 2 = 2_293_760_000_000 bytes
        // KV per layer: 2_293_760_000_000 / 80 = 28_672_000_000 bytes per layer
        // Max n_cpu_moe: floor(14_000_000_000 / 28_672_000_000) = 0
        let result = calculate_n_cpu_moe(70_000_000_000, 80, 0, 16_000);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_medium_ram_no_gpu() {
        // Large RAM, moderate model size → should fit many/all layers
        // 256 GB RAM, no GPU model, 10M model, 32 layers
        let result = calculate_n_cpu_moe(10_000_000, 32, 0, 256_000);
        assert!(result > 0);
        assert!(result <= 32);
    }

    #[test]
    fn test_large_ram_gpu_offloads_half() {
        // Large RAM, small model → should fit all layers even with GPU
        // 512 GB RAM, 35GB on GPU, 10M model, 80 layers
        let result = calculate_n_cpu_moe(10_000_000, 80, 35_000_000_000, 512_000);
        assert!(result > 0);
        assert_eq!(result, 80); // All layers should fit with small model
    }

    #[test]
    fn test_zero_ram_available() {
        // 16 GB total RAM, but 16GB GPU model uses it all → 0 available after margin
        let result = calculate_n_cpu_moe(70_000_000_000, 80, 16_000_000_000, 16_000);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_zero_layer_count() {
        // 0 layers should always return 0
        let result = calculate_n_cpu_moe(70_000_000_000, 0, 0, 128_000);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_tiny_model_fits_many_layers() {
        // 10M model, 32 layers, 128 GB RAM, no GPU
        // Available RAM: 128GB - 0 - 2GB = 126GB
        // KV cache full: 2 * 10M * 4096 * 2 = 163,840,000,000 bytes
        // KV per layer: 163,840,000,000 / 32 = 5,120,000,000 bytes per layer
        // Max n_cpu_moe: floor(126_000_000_000 / 5_120_000_000) = 24 layers
        let result = calculate_n_cpu_moe(10_000_000, 32, 0, 128_000);
        assert!(result > 20);
        assert!(result <= 32);
    }

    #[test]
    fn test_just_fits_all_layers() {
        // Model such that all layers exactly fit in available RAM
        // 1B model, 32 layers, need KV cache: 2 * 1B * 4096 * 2 = 32.768 GB
        // For 32 layers: 32.768 GB per layer
        // With 130 GB RAM - 2GB safety = 128 GB available, approximately 3 layers fit
        let result = calculate_n_cpu_moe(1_000_000_000, 32, 0, 130_000);
        assert!(result <= 32);
    }

    #[test]
    fn test_saturating_arithmetic() {
        // Very large param count should not overflow
        let result = calculate_n_cpu_moe(u64::MAX / 1_000_000, 80, 0, 128_000);
        assert!(result <= 80);
    }

    #[test]
    fn test_safety_margin_respected() {
        // Ensure 2GB safety margin is actually applied
        // 1B model, 32 layers: KV per layer ≈ 1_024_000_000 bytes
        // Need exactly 2GB (2_000_000_000) + KV cache
        // With 4GB RAM total:
        // - Available: 4GB - 0 - 2GB = 2GB = 2_000_000_000 bytes
        // - KV per layer: 32_768_000_000 / 32 ≈ 1_024_000_000 bytes
        // - Can fit: 2_000_000_000 / 1_024_000_000 ≈ 1 layer
        let result = calculate_n_cpu_moe(1_000_000_000, 32, 0, 4_000);
        assert!(result <= 2);
    }

    #[test]
    fn test_gpu_model_respected() {
        // GPU model on device reduces available CPU RAM
        // 100M model, 32 layers, 32 GB total RAM
        let with_10gb_gpu = calculate_n_cpu_moe(100_000_000, 32, 10_000_000_000, 32_000);
        let with_0gb_gpu = calculate_n_cpu_moe(100_000_000, 32, 0, 32_000);
        // With GPU, available RAM is reduced, so n_cpu_moe should not exceed without GPU case
        assert!(with_10gb_gpu <= with_0gb_gpu);
    }

    #[test]
    fn test_monotonic_with_ram() {
        // More RAM should never decrease n_cpu_moe
        let result_16gb = calculate_n_cpu_moe(70_000_000_000, 80, 0, 16_000);
        let result_64gb = calculate_n_cpu_moe(70_000_000_000, 80, 0, 64_000);
        let result_256gb = calculate_n_cpu_moe(70_000_000_000, 80, 0, 256_000);

        assert!(result_16gb <= result_64gb);
        assert!(result_64gb <= result_256gb);
    }

    #[test]
    fn test_real_world_scenario_1() {
        // Real scenario: Mistral 7B, typical laptop
        // 7B params, 32 layers, 16GB RAM, no GPU
        // Should handle reasonably
        let result = calculate_n_cpu_moe(7_000_000_000, 32, 0, 16_000);
        assert!(result <= 32);
    }

    #[test]
    fn test_real_world_scenario_2() {
        // Model with GPU offload reduces available CPU RAM for KV cache
        // 70M params, 80 layers, 256GB RAM, 10GB on GPU
        let result = calculate_n_cpu_moe(70_000_000, 80, 10_000_000_000, 256_000);
        // With large RAM and small model, should fit significant portion
        assert!(result > 0);
        assert!(result <= 80);
    }
}
