//! Integration tests for the full solver pipeline end-to-end.

use moetune::hardware::HardwareProfile;
use moetune::solve::compute_optimal_params;
use moetune::tune::gguf::GgufHeader;

/// Helper to create a synthetic GGUF header
fn synthetic_gguf(param_count: u64, layer_count: u32, quantization: &str) -> GgufHeader {
    GgufHeader {
        param_count,
        layer_count,
        expert_count: 1,
        quantization: quantization.to_string(),
    }
}

/// Helper to create a synthetic hardware profile
fn synthetic_hardware(
    ram_gb: u16,
    vram_mb: u64,
    cpu_cores: u16,
) -> HardwareProfile {
    HardwareProfile {
        os: "Linux".to_string(),
        arch: "x86_64".to_string(),
        cpu_cores,
        cpu_model: "Test CPU".to_string(),
        ram_gb,
        ram_bandwidth_mbps: 60_000,
        disk_random_read_iops: 100_000,
        disk_sequential_read_mbps: 500,
        vram_mb,
        gpu_vendor: "NVIDIA".to_string(),
        is_apple_silicon: false,
    }
}

#[test]
fn test_synthetic_model_scenario() {
    // Test: Synthetic 7B params, 32 layers, Q4_0
    // Hardware: 16GB RAM, 4GB VRAM, 8 cores
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(16, 4_000, 8);

    let result = compute_optimal_params(&gguf, &hardware);
    assert!(result.is_ok(), "should compute params without panic");

    let params = result.unwrap();

    // Validate parameter ranges
    assert!(
        params.n_cpu_moe <= gguf.layer_count,
        "n_cpu_moe {} must not exceed layer_count {}",
        params.n_cpu_moe,
        gguf.layer_count
    );
    assert!(
        params.n_gpu_layers <= gguf.layer_count,
        "n_gpu_layers {} must not exceed layer_count {}",
        params.n_gpu_layers,
        gguf.layer_count
    );
    assert!(
        params.threads >= 1 && params.threads <= hardware.cpu_cores as u32,
        "threads {} must be in [1, {}]",
        params.threads,
        hardware.cpu_cores
    );

    // At least one must be non-zero to have a working config
    assert!(
        params.n_gpu_layers > 0 || params.n_cpu_moe > 0,
        "must have at least one of GPU or CPU layers"
    );

    // GPU model size shouldn't exceed VRAM
    // (7B Q4_0 ≈ 3.5GB, can fit ~1 layer in 4GB VRAM)
    let per_layer_size = (3_500_000_000u64) / (32u64);
    let gpu_size = per_layer_size * (params.n_gpu_layers as u64);
    assert!(
        gpu_size <= (hardware.vram_mb as u64 * 1_000_000),
        "GPU model size {} must fit in VRAM {}",
        gpu_size,
        hardware.vram_mb * 1_000_000
    );
}

#[test]
fn test_large_model_small_device() {
    // Test: 70B model, Q6_K
    // Hardware: 8GB RAM, 2GB VRAM (severe constraint)
    let gguf = synthetic_gguf(70_000_000_000, 80, "Q6_K");
    let hardware = synthetic_hardware(8, 2_000, 4);

    // Should compute params without panic, even on constrained hardware
    let result = compute_optimal_params(&gguf, &hardware);
    // May succeed or fail gracefully; the important thing is no panic
    if let Ok(params) = result {
        // If it succeeds, validate bounds
        assert!(params.n_gpu_layers <= 80);
        assert!(params.n_cpu_moe <= 80);
        assert!(params.threads >= 1 && params.threads <= 4);
    }
    // If it fails, it should be an Err, not a panic
}

#[test]
fn test_well_provisioned_system() {
    // Test: 7B model, 32 layers
    // Hardware: 128GB RAM, 80GB VRAM, 64 cores (well-provisioned server)
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(128, 80_000, 64);

    let result = compute_optimal_params(&gguf, &hardware);
    assert!(result.is_ok(), "should compute params for well-provisioned system");

    let params = result.unwrap();

    // On well-provisioned hardware, should maximize GPU offloading
    // 7B Q4_0 ≈ 3.5GB, can fit ~22 layers in 80GB VRAM
    assert!(
        params.n_gpu_layers >= 20 || params.n_gpu_layers == 32,
        "should maximize GPU layers on well-provisioned hardware, got {}",
        params.n_gpu_layers
    );

    // Thread count should plateau at 16 with 128GB RAM
    assert!(
        params.threads <= 16,
        "threads should plateau at 16, got {}",
        params.threads
    );
}

#[test]
fn test_model_too_large_for_hardware() {
    // Test: Extremely large model on tiny device
    // 700B parameters, Q8_0 (worst case)
    // Hardware: 2GB RAM, 256MB VRAM
    let gguf = synthetic_gguf(700_000_000_000, 80, "Q8_0");
    let hardware = synthetic_hardware(2, 256, 2);

    let result = compute_optimal_params(&gguf, &hardware);

    // Should fail gracefully (bail) rather than panic
    assert!(
        result.is_err(),
        "should fail for model too large, got {:?}",
        result
    );
}

#[test]
fn test_hybrid_gpu_cpu() {
    // Test: Mixed GPU + CPU system
    // 7B model, 32 layers, Q4_0
    // Hardware: 64GB RAM, 24GB VRAM, 16 cores
    // Should offload some layers to GPU, rest to CPU
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(64, 24_000, 16);

    let result = compute_optimal_params(&gguf, &hardware);
    assert!(result.is_ok(), "should work with hybrid setup, got: {:?}", result);

    let params = result.unwrap();
    assert!(params.n_gpu_layers > 0, "should use GPU offloading");
    // With 24GB VRAM and 3.5GB model, should fit multiple layers
    assert!(params.n_gpu_layers >= 5, "should fit at least 5 layers on GPU");
}

#[test]
fn test_single_core_system() {
    // Edge case: Single-core CPU
    // 7B model, 32 layers
    // Hardware: 8GB RAM, 2GB VRAM, 1 core
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(8, 2_000, 1);

    let result = compute_optimal_params(&gguf, &hardware);
    assert!(result.is_ok(), "should work on single-core");

    let params = result.unwrap();
    assert_eq!(params.threads, 1, "single-core should have 1 thread");
}

#[test]
fn test_cli_args_generation() {
    // Test that solver params can be converted to CLI arguments
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(16, 4_000, 8);

    let params = compute_optimal_params(&gguf, &hardware).unwrap();
    let cli_args = params.to_cli_args();

    // Should produce pairs: ["--n-cpu-moe", "X", "--n-gpu-layers", "Y", "--threads", "Z"]
    assert_eq!(cli_args.len(), 6, "should have 6 args (3 flags + 3 values)");
    assert_eq!(cli_args[0], "--n-cpu-moe");
    assert_eq!(cli_args[2], "--n-gpu-layers");
    assert_eq!(cli_args[4], "--threads");

    // Values should parse as valid numbers
    let _ = cli_args[1].parse::<u32>().expect("n_cpu_moe should be u32");
    let _ = cli_args[3].parse::<u32>().expect("n_gpu_layers should be u32");
    let _ = cli_args[5].parse::<u32>().expect("threads should be u32");
}

#[test]
fn test_deterministic_results() {
    // Test that the solver produces deterministic results
    let gguf = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let hardware = synthetic_hardware(16, 4_000, 8);

    let result1 = compute_optimal_params(&gguf, &hardware).unwrap();
    let result2 = compute_optimal_params(&gguf, &hardware).unwrap();

    assert_eq!(
        result1, result2,
        "solver should produce deterministic results"
    );
}

#[test]
fn test_monotonic_with_more_vram() {
    // More VRAM should not decrease GPU layer allocation
    let gguf = synthetic_gguf(70_000_000_000, 80, "Q4_0");

    let hw_low_vram = synthetic_hardware(128, 8_000, 64);
    let hw_mid_vram = synthetic_hardware(128, 32_000, 64);
    let hw_high_vram = synthetic_hardware(128, 80_000, 64);

    let result_low = compute_optimal_params(&gguf, &hw_low_vram).unwrap();
    let result_mid = compute_optimal_params(&gguf, &hw_mid_vram).unwrap();
    let result_high = compute_optimal_params(&gguf, &hw_high_vram).unwrap();

    assert!(
        result_low.n_gpu_layers <= result_mid.n_gpu_layers,
        "more VRAM should increase GPU layers (low={}, mid={})",
        result_low.n_gpu_layers,
        result_mid.n_gpu_layers
    );
    assert!(
        result_mid.n_gpu_layers <= result_high.n_gpu_layers,
        "more VRAM should increase GPU layers (mid={}, high={})",
        result_mid.n_gpu_layers,
        result_high.n_gpu_layers
    );
}

#[test]
fn test_monotonic_with_more_ram() {
    // More RAM should not decrease CPU MoE allocation
    let gguf = synthetic_gguf(70_000_000_000, 80, "Q4_0");

    let hw_low_ram = synthetic_hardware(16, 24_000, 64);
    let hw_mid_ram = synthetic_hardware(64, 24_000, 64);
    let hw_high_ram = synthetic_hardware(256, 24_000, 64);

    let result_low = compute_optimal_params(&gguf, &hw_low_ram).unwrap();
    let result_mid = compute_optimal_params(&gguf, &hw_mid_ram).unwrap();
    let result_high = compute_optimal_params(&gguf, &hw_high_ram).unwrap();

    assert!(
        result_low.n_cpu_moe <= result_mid.n_cpu_moe,
        "more RAM should increase CPU MoE (low={}, mid={})",
        result_low.n_cpu_moe,
        result_mid.n_cpu_moe
    );
    assert!(
        result_mid.n_cpu_moe <= result_high.n_cpu_moe,
        "more RAM should increase CPU MoE (mid={}, high={})",
        result_mid.n_cpu_moe,
        result_high.n_cpu_moe
    );
}

#[test]
fn test_quantization_affects_model_size() {
    // Different quantizations should affect layer allocation
    let gguf_q4_0 = synthetic_gguf(7_000_000_000, 32, "Q4_0");
    let gguf_q8_0 = synthetic_gguf(7_000_000_000, 32, "Q8_0");
    let hardware = synthetic_hardware(16, 4_000, 8);

    let result_q4 = compute_optimal_params(&gguf_q4_0, &hardware).unwrap();
    let result_q8 = compute_optimal_params(&gguf_q8_0, &hardware).unwrap();

    // Q4_0 (more compressed) should allow more GPU layers than Q8_0
    assert!(
        result_q4.n_gpu_layers >= result_q8.n_gpu_layers,
        "Q4_0 (more compressed) should fit more layers than Q8_0 in same VRAM"
    );
}
