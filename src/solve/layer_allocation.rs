//! Phase 2: GPU layer offloading (`-ngl`) calculation.
//! Determines how many transformer layers fit in VRAM given model size and available GPU memory.

/// Calculate maximum number of layers that fit in VRAM.
///
/// # Arguments
/// * `model_size` - Total model size in bytes
/// * `vram_mb` - Available VRAM in MB
/// * `layer_count` - Total layers in model
///
/// # Returns
/// Number of layers that fit in VRAM, clamped to [0, layer_count]
pub fn calculate_max_gpu_layers(model_size: u64, vram_mb: u32, layer_count: u32) -> u32 {
    if layer_count == 0 {
        return 0;
    }

    // Available VRAM after safety margin
    let vram_bytes = vram_mb as u64 * 1_000_000;
    let available_vram = vram_bytes.saturating_sub(1_000_000_000);

    // Calculate max layers that fit
    // Formula: max_layers = (available_vram * layer_count) / model_size
    // This avoids precision loss from dividing model_size by layer_count
    let max_layers = if model_size > available_vram {
        ((available_vram * (layer_count as u64)) / model_size) as u32
    } else {
        layer_count
    };

    // Clamp to valid range
    max_layers.min(layer_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_vram_partial_fit() {
        // 1 GB VRAM, 70B model (140 GB), 80 layers
        // Available after safety margin: 1GB - 1GB = 0
        // Should return 0
        let model_size = 140 * 1_000_000_000;
        let vram_mb = 1000;
        let layer_count = 80;

        let result = calculate_max_gpu_layers(model_size, vram_mb, layer_count);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_medium_vram_partial_fit() {
        // 24 GB VRAM, 70B model (70 GB), 80 layers
        // Available after safety margin: 24GB - 1GB = 23GB = 23_000_000_000 bytes
        // Per-layer size: 70_000_000_000 / 80 = 875_000_000 bytes
        // Max layers: 23_000_000_000 / 875_000_000 ≈ 26 layers
        let model_size = 70 * 1_000_000_000;
        let vram_mb = 24_000;
        let layer_count = 80;

        let result = calculate_max_gpu_layers(model_size, vram_mb, layer_count);
        assert!(result > 0 && result < layer_count);
        assert!(result <= 27); // ~26-27 layers should fit
    }

    #[test]
    fn test_large_vram_full_fit() {
        // 80 GB VRAM, 70B model (70 GB), 80 layers
        // Available after safety margin: 80GB - 1GB = 79GB > 70GB model size
        // Should return full layer_count
        let model_size = 70 * 1_000_000_000;
        let vram_mb = 80_000;
        let layer_count = 80;

        let result = calculate_max_gpu_layers(model_size, vram_mb, layer_count);
        assert_eq!(result, layer_count);
    }

    #[test]
    fn test_zero_vram() {
        // 0 VRAM should return 0
        let result = calculate_max_gpu_layers(140 * 1_000_000_000, 0, 80);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_zero_layers() {
        // 0 layers should always return 0
        let result = calculate_max_gpu_layers(70 * 1_000_000_000, 24_000, 0);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_exact_fit() {
        // Model exactly fits in available VRAM
        let model_size = 10 * 1_000_000_000; // 10 GB
        let vram_mb = 11_000; // 11 GB total, 10 GB available after margin
        let layer_count = 80;

        let result = calculate_max_gpu_layers(model_size, vram_mb, layer_count);
        assert_eq!(result, layer_count);
    }

    #[test]
    fn test_one_byte_over() {
        // Model one byte over available VRAM
        let model_size = 10 * 1_000_000_000 + 1;
        let vram_mb = 11_000; // 11 GB total, 10 GB available after margin
        let layer_count = 80;

        let result = calculate_max_gpu_layers(model_size, vram_mb, layer_count);
        assert!(result < layer_count);
    }
}
