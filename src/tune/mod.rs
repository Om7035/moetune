pub mod bisect;
pub mod engine;
pub mod gguf;

use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

pub struct TuneResult {
    pub parameters: HashMap<String, u32>,
    pub best_tok_s: f64,
    pub command_line: String,
}

pub fn tune(model_path: &Path, _output_dir: Option<&Path>) -> Result<TuneResult> {
    println!("Parsing GGUF header...");
    let gguf = gguf::parse_gguf(model_path)?;
    println!(
        "  Params: {}, Layers: {}, Experts: {}",
        gguf.param_count, gguf.layer_count, gguf.expert_count
    );

    println!("\nProbing hardware...");
    let hardware = crate::hardware::probe_hardware();
    crate::hardware::cleanup_bench_file();
    println!("  RAM: {} GB, VRAM: {} MB", hardware.ram_gb, hardware.vram_mb);

    let mut params = HashMap::new();
    let mut best_tok_s = 0.0f64;

    // Determine reasonable bounds for --n-cpu-moe (use layer count)
    let max_n_cpu_moe = gguf.layer_count;
    if max_n_cpu_moe == 0 {
        anyhow::bail!("Could not determine layer count from GGUF header");
    }

    println!("\nBisecting --n-cpu-moe (range 0-{})...", max_n_cpu_moe);
    println!("(Requires llama.cpp to be in PATH and model to be available)");

    let result = bisect::bisect_parameter(
        "--n-cpu-moe",
        0,
        max_n_cpu_moe as u32,
        model_path,
        "Hello, how are you?",
        30,
    )?;

    params.insert(result.parameter.clone(), result.best_value);
    best_tok_s = result.best_tok_s;

    let command_line = format!(
        "llama-cli --model {} --n-cpu-moe {}",
        model_path.display(),
        result.best_value
    );

    Ok(TuneResult {
        parameters: params,
        best_tok_s,
        command_line,
    })
}
