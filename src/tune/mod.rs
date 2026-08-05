pub mod bisect;
pub mod engine;
pub mod gguf;

use anyhow::Result;
use std::path::Path;

pub struct TuneResult {
    pub parameters: std::collections::HashMap<String, u32>,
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

    println!("Tuning not yet implemented");

    Ok(TuneResult {
        parameters: std::collections::HashMap::new(),
        best_tok_s: 0.0,
        command_line: String::new(),
    })
}
