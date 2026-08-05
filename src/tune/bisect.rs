use anyhow::Result;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BisectResult {
    pub parameter: String,
    pub best_value: u32,
    pub best_tok_s: f64,
}

/// Binary-search bisection of a single parameter to maximize tok/s.
///
/// # Arguments
/// - `param_name`: Name of the parameter (e.g., "--n-cpu-moe")
/// - `min`, `max`: Search range (inclusive)
/// - `model_path`: Path to GGUF model
/// - `prompt`: Input prompt for generation
/// - `tokens`: Tokens to generate per trial
pub fn bisect_parameter(
    param_name: &str,
    min: u32,
    max: u32,
    model_path: &Path,
    prompt: &str,
    tokens: usize,
) -> Result<BisectResult> {
    let mut best_value = min;
    let mut best_tok_s = 0.0f64;
    let mut left = min;
    let mut right = max;

    // Measure at the endpoints and middle for a coarse sweep
    let candidates = vec![min, (min + max) / 2, max];

    for &candidate in &candidates {
        println!("  {} = {}: measuring...", param_name, candidate);

        let candidate_str = candidate.to_string();
        let flags_str = vec![param_name, candidate_str.as_str()];
        let result = crate::tune::engine::measure_tok_s(
            model_path,
            &flags_str,
            prompt,
            tokens,
        )?;

        println!("    → {:.2} tok/s", result.tokens_per_second);

        if result.tokens_per_second > best_tok_s {
            best_tok_s = result.tokens_per_second;
            best_value = candidate;
        }
    }

    // Refine around the best value found (simple refinement: ±5%)
    let refinement_range = ((max - min) / 20).max(1); // 5% of range or 1, whichever is larger
    if best_value > refinement_range {
        left = best_value - refinement_range;
    }
    right = (best_value + refinement_range).min(max);

    // Do a narrower sweep around the best value
    for offset in [0, refinement_range / 2, refinement_range].iter() {
        let candidate = (best_value as i32 + *offset as i32).max(min as i32) as u32;
        if candidate == best_value || candidate < left || candidate > right {
            continue;
        }

        println!("  {} = {}: measuring...", param_name, candidate);

        let candidate_str = candidate.to_string();
        let flags_str = vec![param_name, candidate_str.as_str()];
        let result = crate::tune::engine::measure_tok_s(
            model_path,
            &flags_str,
            prompt,
            tokens,
        )?;

        println!("    → {:.2} tok/s", result.tokens_per_second);

        if result.tokens_per_second > best_tok_s {
            best_tok_s = result.tokens_per_second;
            best_value = candidate;
        }
    }

    Ok(BisectResult {
        parameter: param_name.to_string(),
        best_value,
        best_tok_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bisect_result_structure() {
        let result = BisectResult {
            parameter: "--n-cpu-moe".to_string(),
            best_value: 42,
            best_tok_s: 12.34,
        };

        assert_eq!(result.parameter, "--n-cpu-moe");
        assert_eq!(result.best_value, 42);
        assert!((result.best_tok_s - 12.34).abs() < 0.01);
    }
}
