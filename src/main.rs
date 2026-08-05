mod cli;
mod generate;
mod hardware;
mod metrics;
mod rules;
mod solve;
mod tune;
mod validate;

use anyhow::Result;
use clap::Parser;
use cli::{Args, Commands};

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Commands::Profile { json } => run_profile(json),
        Commands::Generate {
            engine,
            model_path,
            output_dir,
        } => run_generate(&engine, model_path.as_deref(), &output_dir),
        Commands::Test { config_path } => run_test(&config_path),
        Commands::Tune { model, output_dir } => run_tune(&model, output_dir.as_deref()),
        Commands::Compare { model, measured_tok_s } => run_compare(&model, measured_tok_s),
        Commands::Explain { model } => run_explain(&model),
    }
}

fn run_profile(json: bool) -> Result<()> {
    let profile = hardware::probe_hardware();
    hardware::cleanup_bench_file();
    if json {
        println!("{}", serde_json::to_string_pretty(&profile)?);
    } else {
        println!("{profile:#?}");
    }
    Ok(())
}

fn run_generate(engine: &str, model_path: Option<&str>, output_dir: &str) -> Result<()> {
    let profile = hardware::probe_hardware();
    hardware::cleanup_bench_file();

    // Parse GGUF header if model path provided
    let gguf_header = if let Some(path) = model_path {
        tune::gguf::parse_gguf(std::path::Path::new(path))?
    } else {
        anyhow::bail!("--model path required for generate command")
    };

    // Use solver to compute optimal parameters
    let params = solve::compute_optimal_params(&gguf_header, &profile)?;
    let config = generate::config_builder::build_config(engine, model_path, &params)?;
    generate::write_outputs(&config, output_dir)?;
    println!(
        "Solver recommended: --n-cpu-moe={}, --n-gpu-layers={}, --threads={}",
        params.n_cpu_moe, params.n_gpu_layers, params.threads
    );
    Ok(())
}

fn run_test(config_path: &str) -> Result<()> {
    let passed = validate::runner::run_test(config_path)?;
    if !passed {
        std::process::exit(1);
    }
    Ok(())
}

fn run_tune(model_path: &std::path::Path, output_dir: Option<&std::path::Path>) -> Result<()> {
    let result = tune::tune(model_path, output_dir)?;
    println!("\nBest configuration found:");
    println!("  Tokens/sec: {:.2}", result.best_tok_s);
    println!("  Command: {}", result.command_line);
    Ok(())
}

fn run_compare(model_path: &std::path::Path, measured_tok_s: f64) -> Result<()> {
    let gguf = tune::gguf::parse_gguf(model_path)?;
    let hardware = hardware::probe_hardware();
    hardware::cleanup_bench_file();
    let params = solve::compute_optimal_params(&gguf, &hardware)?;

    let predicted_tok_s = estimate_tok_s(&params, &hardware, &gguf);
    let comparison = metrics::tracker::compare(predicted_tok_s, measured_tok_s);

    println!("\n{}", comparison);

    if comparison.error_pct.abs() > 20.0 {
        println!("\nNote: Error > 20%. Consider running `moetune tune --model <path>` for empirical optimization.");
    }
    Ok(())
}

fn run_explain(model_path: &std::path::Path) -> Result<()> {
    let gguf = tune::gguf::parse_gguf(model_path)?;
    let hardware = hardware::probe_hardware();
    hardware::cleanup_bench_file();
    let params = solve::compute_optimal_params(&gguf, &hardware)?;

    let explanation = metrics::explainer::explain_parameters(&params, &gguf, &hardware);
    println!("\n{}", explanation);

    let sensitivities = metrics::explainer::compute_sensitivity(&params, &gguf, &hardware);
    println!("Sensitivity Analysis:");
    for sens in sensitivities {
        println!("{}", sens);
    }
    Ok(())
}

/// Estimate predicted tok/s based on recommended parameters and hardware.
/// ponytail: Simple linear heuristic, upgrade if accuracy matters later.
fn estimate_tok_s(params: &solve::types::RecommendedParams, hardware: &hardware::HardwareProfile, gguf: &tune::gguf::GgufHeader) -> f64 {
    let base_tok_s = 5.0;

    // GPU boost: normalized to layer count
    let gpu_boost = if gguf.layer_count > 0 {
        (params.n_gpu_layers as f64 / gguf.layer_count as f64) * 0.3
    } else {
        0.0
    };

    // Thread boost: normalized to reasonable core count
    let thread_boost = (params.threads as f64 / 8.0).min(1.0) * 0.2;

    // VRAM impact: extra penalty if very tight
    let vram_penalty = if params.n_gpu_layers > 0 && hardware.vram_mb < 2048 {
        -0.5
    } else {
        0.0
    };

    (base_tok_s + gpu_boost + thread_boost + vram_penalty).max(1.0)
}
