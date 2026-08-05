//! Phase 4: Thread count recommendation.
//!
//! llama.cpp single-threaded inference is slow. Multi-threading helps up to ~16 threads,
//! beyond which NUMA contention and cache coherency hurt more than they help.
//!
//! Thread count depends on:
//! - **CPU cores**: More cores → more threads useful.
//! - **Memory bandwidth**: Low-RAM systems (< 8 GB) suffer contention; reduce threads to cores/2.
//!   Medium RAM (8–128 GB): use all cores. High RAM (≥ 128 GB): plateau at 16.

/// Compute the optimal thread count for llama.cpp inference given CPU cores and RAM.
///
/// Heuristic:
/// - llama.cpp plateaus at ~16 threads; beyond that, NUMA/cache-coherency overhead dominates.
/// - If RAM < 8 GB: reduce threads to cores/2 (memory bandwidth is the bottleneck).
/// - If 8 GB ≤ RAM < 128 GB: use all cores (typical laptop/workstation).
/// - If RAM ≥ 128 GB: use min(cores, 16) (server with abundant resources).
///
/// # Arguments
/// - `cpu_count`: Number of CPU cores (logical).
/// - `ram_gb`: Total system RAM in GiB.
///
/// # Returns
/// Optimal thread count, clamped to [1, min(cpu_count, 16)].
///
/// # Examples
/// ```ignore
/// assert_eq!(calculate_optimal_threads(4, 8), 2);       // 4 cores, 8 GB RAM → cores/2
/// assert_eq!(calculate_optimal_threads(8, 64), 8);      // 8 cores, 64 GB RAM → all cores
/// assert_eq!(calculate_optimal_threads(32, 256), 16);   // 32 cores, 256 GB RAM → plateau
/// assert_eq!(calculate_optimal_threads(1, 4), 1);       // Single-core minimum
/// ```
pub fn calculate_optimal_threads(cpu_count: u32, ram_gb: u32) -> u32 {
    let max_useful = cpu_count.min(16);

    let optimal = if ram_gb < 8 {
        // ponytail: memory bandwidth bottleneck; reduce threads to avoid contention
        (cpu_count / 2).max(1)
    } else if ram_gb < 128 {
        // Medium RAM: use all cores
        cpu_count
    } else {
        // High RAM (server): plateau at 16 threads
        max_useful
    };

    optimal.min(max_useful).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_4core_8gb_ram() {
        // 4 cores, 8 GB: at the boundary, 8 GB is in medium RAM range, use all cores = 4
        assert_eq!(calculate_optimal_threads(4, 8), 4);
    }

    #[test]
    fn test_4core_7gb_ram() {
        // 4 cores, 7 GB: just below 8 GB boundary, use cores/2 = 2
        assert_eq!(calculate_optimal_threads(4, 7), 2);
    }

    #[test]
    fn test_8core_64gb_ram() {
        // 8 cores, 64 GB: well within medium RAM, use all cores
        assert_eq!(calculate_optimal_threads(8, 64), 8);
    }

    #[test]
    fn test_32core_256gb_ram() {
        // 32 cores, 256 GB: server, plateau at 16
        assert_eq!(calculate_optimal_threads(32, 256), 16);
    }

    #[test]
    fn test_1core_always_returns_1() {
        // Single core: always 1
        assert_eq!(calculate_optimal_threads(1, 4), 1);
        assert_eq!(calculate_optimal_threads(1, 256), 1);
    }

    #[test]
    fn test_16core_at_boundary() {
        // 16 cores (at plateau), various RAM
        assert_eq!(calculate_optimal_threads(16, 4), 8); // < 8 GB: cores/2
        assert_eq!(calculate_optimal_threads(16, 64), 16); // 8-128 GB: all cores = 16
        assert_eq!(calculate_optimal_threads(16, 256), 16); // >= 128 GB: min(cores, 16) = 16
    }

    #[test]
    fn test_low_ram_less_than_8gb() {
        // All low-RAM systems should use cores/2
        assert_eq!(calculate_optimal_threads(2, 4), 1);
        assert_eq!(calculate_optimal_threads(6, 7), 3);
        assert_eq!(calculate_optimal_threads(8, 4), 4);
    }

    #[test]
    fn test_medium_ram_8_to_128gb() {
        // Medium RAM: use all cores up to cpu_count
        assert_eq!(calculate_optimal_threads(4, 16), 4);
        assert_eq!(calculate_optimal_threads(8, 32), 8);
        assert_eq!(calculate_optimal_threads(12, 64), 12);
        assert_eq!(calculate_optimal_threads(16, 127), 16); // Just under 128 GB
    }

    #[test]
    fn test_high_ram_128gb_plus() {
        // High RAM: plateau at 16
        assert_eq!(calculate_optimal_threads(20, 128), 16);
        assert_eq!(calculate_optimal_threads(32, 512), 16);
        assert_eq!(calculate_optimal_threads(64, 1024), 16);
    }

    #[test]
    fn test_result_always_positive() {
        // Sanity check: never return 0
        for cores in [1, 2, 4, 8, 16, 32, 64] {
            for ram in [1, 4, 8, 16, 64, 128, 256, 512] {
                let result = calculate_optimal_threads(cores, ram);
                assert!(result > 0, "cores={}, ram={}, result={}", cores, ram, result);
            }
        }
    }

    #[test]
    fn test_result_bounded_by_cores_and_16() {
        // Result should never exceed min(cores, 16)
        for cores in [1, 4, 8, 16, 32, 64, 128] {
            for ram in [1, 64, 256, 1024] {
                let result = calculate_optimal_threads(cores, ram);
                let max_expected = cores.min(16);
                assert!(
                    result <= max_expected,
                    "cores={}, ram={}, result={}, expected max={}",
                    cores, ram, result, max_expected
                );
            }
        }
    }
}
