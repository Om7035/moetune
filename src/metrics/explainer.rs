use crate::hardware::HardwareProfile;
use crate::solve::quantization::{quantization_factor, QuantizationType};
use crate::solve::types::RecommendedParams;
use crate::tune::gguf::GgufHeader;

pub struct Explanation {
    pub phase_explanations: Vec<String>,
    pub total: String,
}

pub fn explain_parameters(
    params: &RecommendedParams,
    gguf: &GgufHeader,
    hardware: &HardwareProfile,
) -> Explanation {
    let mut explanations = Vec::new();

    // Phase 1: Quantization
    let qtype_str = &gguf.quantization;
    let factor = quantization_factor(parse_quantization(qtype_str));
    let model_size_gb = (gguf.param_count as f64 * factor as f64) / 1e9;
    explanations.push(format!(
        "Phase 1: Model is {:.1} GB at {} ({} params x {:.2} factor)",
        model_size_gb,
        qtype_str,
        gguf.param_count / 1_000_000_000,
        factor
    ));

    // Phase 2: GPU Allocation
    if params.n_gpu_layers > 0 && gguf.layer_count > 0 {
        let layer_size_mb = (model_size_gb * 1024.0) / gguf.layer_count as f64;
        let gpu_used_gb = (layer_size_mb * params.n_gpu_layers as f64) / 1024.0;
        let vram_available_gb = hardware.vram_mb as f64 / 1024.0;
        explanations.push(format!(
            "Phase 2: GPU fits {} layers in {:.1} GB VRAM ({:.1} GB used, {:.1} GB safety margin)",
            params.n_gpu_layers,
            vram_available_gb,
            gpu_used_gb,
            (vram_available_gb - gpu_used_gb - 1.0).max(0.0)
        ));
    } else {
        explanations.push("Phase 2: No GPU layers (entire model on CPU)".to_string());
    }

    // Phase 3: CPU Expert Routing
    if params.n_cpu_moe > 0 && gguf.layer_count > 0 {
        let kv_cache_mb = (gguf.param_count as f64 * 4096.0 * 2.0 * 2.0) / 1e6;
        let per_layer_kv_mb = kv_cache_mb / gguf.layer_count as f64;
        let cpu_kv_mb = per_layer_kv_mb * params.n_cpu_moe as f64;
        explanations.push(format!(
            "Phase 3: CPU MoE: {} layers (KV cache = {:.0} MB x {} = {:.0} MB budget {:.0} MB)",
            params.n_cpu_moe,
            per_layer_kv_mb,
            params.n_cpu_moe,
            cpu_kv_mb,
            hardware.ram_gb as f64 * 1024.0 * 0.5 // Rough budget estimate
        ));
    } else {
        explanations.push("Phase 3: No CPU MoE (expert prefetch disabled)".to_string());
    }

    // Phase 4: Thread Count
    let plateau_note = if params.threads >= 16 {
        " (llama.cpp saturation point)"
    } else if hardware.cpu_cores as u32 > 16 {
        " (CPU has more cores but plateau prevents benefit)"
    } else {
        ""
    };
    explanations.push(format!(
        "Phase 4: {} threads chosen ({} cores detected{})",
        params.threads, hardware.cpu_cores, plateau_note
    ));

    // Summary
    let total = format!(
        "Total: {} GPU layers + {} CPU layers = full model across device",
        params.n_gpu_layers, params.n_cpu_moe
    );

    Explanation {
        phase_explanations: explanations,
        total,
    }
}

fn parse_quantization(s: &str) -> QuantizationType {
    match s.to_uppercase().as_str() {
        "Q4_0" => QuantizationType::Q4_0,
        "Q5_K" => QuantizationType::Q5_K,
        "Q6_K" => QuantizationType::Q6_K,
        "Q8_0" => QuantizationType::Q8_0,
        _ => QuantizationType::Unknown,
    }
}

impl std::fmt::Display for Explanation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Parameter Explanation")?;
        writeln!(f, "=====================")?;
        for exp in &self.phase_explanations {
            writeln!(f, "{}", exp)?;
        }
        writeln!(f)?;
        writeln!(f, "Summary: {}", self.total)?;
        Ok(())
    }
}

pub fn compute_sensitivity(
    params: &RecommendedParams,
    gguf: &GgufHeader,
    _hardware: &HardwareProfile,
) -> Vec<crate::metrics::types::Sensitivity> {
    use crate::metrics::types::Sensitivity;
    let mut sensitivities = vec![];

    // Sensitivity: n_cpu_moe +/-1
    if params.n_cpu_moe > 0 {
        sensitivities.push(Sensitivity {
            param_name: "n_cpu_moe".to_string(),
            delta: "-1".to_string(),
            estimated_tok_s_change_pct: -5.0, // Fewer experts, less prefetch parallelism
        });
    }
    if params.n_cpu_moe < gguf.layer_count {
        sensitivities.push(Sensitivity {
            param_name: "n_cpu_moe".to_string(),
            delta: "+1".to_string(),
            estimated_tok_s_change_pct: 3.0, // More experts, better routing
        });
    }

    // Sensitivity: n_gpu_layers +/-1
    if params.n_gpu_layers > 0 {
        sensitivities.push(Sensitivity {
            param_name: "n_gpu_layers".to_string(),
            delta: "-1".to_string(),
            estimated_tok_s_change_pct: -3.0, // Less GPU, more CPU fallback
        });
    }
    if params.n_gpu_layers < gguf.layer_count {
        sensitivities.push(Sensitivity {
            param_name: "n_gpu_layers".to_string(),
            delta: "+1".to_string(),
            estimated_tok_s_change_pct: 2.5, // More GPU prefetch
        });
    }

    // Sensitivity: threads +/-1
    if params.threads > 1 {
        sensitivities.push(Sensitivity {
            param_name: "threads".to_string(),
            delta: "-1".to_string(),
            estimated_tok_s_change_pct: -2.0, // Less parallelism
        });
    }
    if params.threads < 16 {
        sensitivities.push(Sensitivity {
            param_name: "threads".to_string(),
            delta: "+1".to_string(),
            estimated_tok_s_change_pct: 2.0, // More parallelism
        });
    } else {
        // Already at plateau
        sensitivities.push(Sensitivity {
            param_name: "threads".to_string(),
            delta: "+1".to_string(),
            estimated_tok_s_change_pct: -0.5, // Contention (negative)
        });
    }

    sensitivities
}

impl std::fmt::Display for crate::metrics::types::Sensitivity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign = if self.estimated_tok_s_change_pct >= 0.0 { "+" } else { "" };
        write!(
            f,
            "  {} {} {} -> {}{:.1}% tok/s",
            self.param_name,
            self.delta,
            self.estimated_tok_s_change_pct.abs(),
            sign,
            self.estimated_tok_s_change_pct
        )
    }
}

#[cfg(test)]
mod sensitivity_tests {
    use super::*;
    use super::tests::hw;

    #[test]
    fn test_sensitivity_has_entries() {
        let params = RecommendedParams { n_cpu_moe: 2, n_gpu_layers: 28, threads: 8 };
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q4_0".to_string(),
        };
        let hardware = hw(16, 4096, 8);
        let sens = compute_sensitivity(&params, &gguf, &hardware);
        assert!(sens.len() > 0);
        assert!(sens.iter().any(|s| s.param_name == "n_cpu_moe"));
        assert!(sens.iter().any(|s| s.param_name == "n_gpu_layers"));
        assert!(sens.iter().any(|s| s.param_name == "threads"));
    }

    #[test]
    fn test_sensitivity_display() {
        let sens = crate::metrics::types::Sensitivity {
            param_name: "n_cpu_moe".to_string(),
            delta: "-1".to_string(),
            estimated_tok_s_change_pct: -5.0,
        };
        let s = sens.to_string();
        assert!(s.contains("n_cpu_moe"));
        assert!(s.contains("-1"));
        assert!(s.contains("-5"));
    }

    #[test]
    fn test_sensitivity_at_plateau() {
        // threads=16 is the plateau; adding more should show contention
        let params = RecommendedParams { n_cpu_moe: 0, n_gpu_layers: 28, threads: 16 };
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q4_0".to_string(),
        };
        let hardware = hw(16, 4096, 32); // Many cores available
        let sens = compute_sensitivity(&params, &gguf, &hardware);
        let plateau_entry = sens.iter().find(|s| s.param_name == "threads" && s.delta == "+1");
        assert!(plateau_entry.is_some());
        assert!(plateau_entry.unwrap().estimated_tok_s_change_pct < 0.0); // Negative at plateau
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn hw(ram_gb: u16, vram_mb: u64, cpu_cores: u16) -> HardwareProfile {
        HardwareProfile {
            os: "test".to_string(),
            arch: "x86_64".to_string(),
            cpu_cores,
            cpu_model: "test-cpu".to_string(),
            ram_gb,
            ram_bandwidth_mbps: 0,
            disk_random_read_iops: 0,
            disk_sequential_read_mbps: 0,
            vram_mb,
            gpu_vendor: "test".to_string(),
            is_apple_silicon: false,
        }
    }

    #[test]
    fn test_explain_7b_model() {
        let params = RecommendedParams {
            n_cpu_moe: 0,
            n_gpu_layers: 28,
            threads: 8,
        };
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q4_0".to_string(),
        };
        let hardware = hw(16, 4096, 8);
        let exp = explain_parameters(&params, &gguf, &hardware);
        assert_eq!(exp.phase_explanations.len(), 4);
        assert!(exp.total.contains("GPU") && exp.total.contains("CPU"));
    }

    #[test]
    fn test_explain_no_gpu() {
        let params = RecommendedParams {
            n_cpu_moe: 32,
            n_gpu_layers: 0,
            threads: 8,
        };
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q8_0".to_string(),
        };
        let hardware = hw(64, 0, 16);
        let exp = explain_parameters(&params, &gguf, &hardware);
        let s = exp.to_string();
        assert!(s.contains("No GPU layers"));
    }

    #[test]
    fn test_explain_display() {
        let params = RecommendedParams {
            n_cpu_moe: 0,
            n_gpu_layers: 28,
            threads: 8,
        };
        let gguf = GgufHeader {
            param_count: 7_000_000_000,
            layer_count: 32,
            expert_count: 1,
            quantization: "Q4_0".to_string(),
        };
        let hardware = hw(16, 4096, 8);
        let exp = explain_parameters(&params, &gguf, &hardware);
        let s = exp.to_string();
        assert!(s.contains("Parameter Explanation"));
        assert!(s.contains("Summary"));
    }
}
