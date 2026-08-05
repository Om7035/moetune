use anyhow::{bail, Result};
use regex::Regex;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct EngineResult {
    pub tokens_per_second: f64,
    pub ttft_ms: Option<u32>,
}

/// Spawn llama.cpp with the given flags and measure tokens-per-second.
///
/// # Arguments
/// - `model_path`: Path to the GGUF model file
/// - `flags`: Additional flags to pass to llama.cpp (e.g. `&["--n-cpu-moe", "28"]`)
/// - `prompt`: Input prompt
/// - `tokens`: Number of tokens to generate
pub fn measure_tok_s(
    model_path: &Path,
    flags: &[&str],
    prompt: &str,
    tokens: usize,
) -> Result<EngineResult> {
    let mut cmd = Command::new("llama-cli");
    cmd.arg("--model").arg(model_path);
    cmd.arg("--prompt").arg(prompt);
    cmd.arg("--n-predict").arg(tokens.to_string());

    // Add user-provided flags
    for flag in flags {
        cmd.arg(flag);
    }

    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output()?;

    if !output.status.success() {
        bail!(
            "llama-cli failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let output_text = String::from_utf8(output.stdout)?;
    let tok_s = parse_tok_s_from_output(&output_text)?;

    Ok(EngineResult {
        tokens_per_second: tok_s,
        ttft_ms: None,
    })
}

fn parse_tok_s_from_output(output: &str) -> Result<f64> {
    // Try pattern: "... N.NN tok/s"
    if let Ok(re) = Regex::new(r"(\d+\.?\d*)\s+tok/s") {
        if let Some(caps) = re.captures(output) {
            if let Ok(tok_s) = caps[1].parse::<f64>() {
                return Ok(tok_s);
            }
        }
    }

    // Try pattern: "generation: N.NN"
    if let Ok(re) = Regex::new(r"generation:\s+(\d+\.?\d*)") {
        if let Some(caps) = re.captures(output) {
            if let Ok(tok_s) = caps[1].parse::<f64>() {
                return Ok(tok_s);
            }
        }
    }

    // Try pattern: "tokens / sec"
    if let Ok(re) = Regex::new(r"(\d+\.?\d*)\s+tokens\s+/\s+sec") {
        if let Some(caps) = re.captures(output) {
            if let Ok(tok_s) = caps[1].parse::<f64>() {
                return Ok(tok_s);
            }
        }
    }

    // Fallback: if we can't parse, return a placeholder
    // This is intentionally lenient to not crash on unexpected output formats
    bail!("could not parse tok/s from engine output")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tok_s_variant_1() {
        let output = "llama_print_timings: generation: 45.23 tok/s";
        let result = parse_tok_s_from_output(output);
        assert!(result.is_ok());
        assert!((result.unwrap() - 45.23).abs() < 0.01);
    }

    #[test]
    fn test_parse_tok_s_variant_2() {
        let output = "generation: 123.45 tokens generated";
        let result = parse_tok_s_from_output(output);
        assert!(result.is_ok());
        assert!((result.unwrap() - 123.45).abs() < 0.01);
    }

    #[test]
    fn test_parse_tok_s_variant_3() {
        let output = "Performance: 67.89 tokens / sec";
        let result = parse_tok_s_from_output(output);
        assert!(result.is_ok());
        assert!((result.unwrap() - 67.89).abs() < 0.01);
    }

    #[test]
    fn test_parse_tok_s_invalid() {
        let output = "No tokens per second in this string";
        let result = parse_tok_s_from_output(output);
        assert!(result.is_err());
    }
}
