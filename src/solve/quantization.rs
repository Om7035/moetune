/// Quantization type parsed from GGUF metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantizationType {
    Q4_0,
    Q5_K,
    Q6_K,
    Q8_0,
    Unknown,
}

/// Reduction factor applied to the float16 baseline size to get true in-memory size.
pub fn quantization_factor(qtype: QuantizationType) -> f32 {
    match qtype {
        QuantizationType::Q4_0 => 0.5,
        QuantizationType::Q5_K => 0.52,
        QuantizationType::Q6_K => 0.66,
        QuantizationType::Q8_0 => 1.0,
        // ponytail: unknown treated as worst case (full precision) per architecture plan
        QuantizationType::Unknown => 1.0,
    }
}

/// True in-memory model size in bytes.
///
/// `quantization_factor` is bytes-per-parameter (e.g. Q4_0 ~= 0.5 bytes/param = 4 bits/param),
/// so size = param_count * factor. A 7B model at Q4_0 comes out to ~3.5GB, matching real-world
/// llama.cpp GGUF sizes.
pub fn model_size_bytes(param_count: u64, quantization_type: QuantizationType) -> u64 {
    (param_count as f64 * quantization_factor(quantization_type) as f64) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_q4_0() {
        assert_eq!(quantization_factor(QuantizationType::Q4_0), 0.5);
    }

    #[test]
    fn factor_q5_k() {
        assert_eq!(quantization_factor(QuantizationType::Q5_K), 0.52);
    }

    #[test]
    fn factor_q6_k() {
        assert_eq!(quantization_factor(QuantizationType::Q6_K), 0.66);
    }

    #[test]
    fn factor_q8_0() {
        assert_eq!(quantization_factor(QuantizationType::Q8_0), 1.0);
    }

    #[test]
    fn model_size_7b_q4_0_is_about_3_5gb() {
        let param_count = 7_000_000_000u64;
        let size = model_size_bytes(param_count, QuantizationType::Q4_0);
        // 7e9 params * 0.5 bytes/param = 3.5e9 bytes = ~3.5GB
        let expected = 3_500_000_000u64;
        let diff = (size as i64 - expected as i64).abs();
        assert!(diff < 1_000, "expected ~{expected}, got {size}");
    }
}
