mod cli;
mod generate;
mod hardware;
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
