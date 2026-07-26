mod cli;
mod generate;
mod hardware;
mod rules;
mod telemetry;
mod validate;

use anyhow::Result;
use clap::Parser;
use cli::{Args, Commands};

fn main() -> Result<()> {
    let args = Args::parse();
    if args.verbose {
        std::env::set_var("RUST_LOG", "debug");
    }
    env_logger::init();

    match args.command {
        Commands::Profile { json } => run_profile(json),
        Commands::Generate {
            engine,
            model_path,
            output_dir,
        } => run_generate(&engine, model_path.as_deref(), &output_dir),
        Commands::Test { config_path } => run_test(&config_path),
        Commands::Share { force } => run_share(force),
    }
}

fn run_profile(json: bool) -> Result<()> {
    let profile = hardware::probe_hardware();
    if json {
        println!("{}", serde_json::to_string_pretty(&profile)?);
    } else {
        println!("{profile:#?}");
    }
    Ok(())
}

fn run_generate(engine: &str, model_path: Option<&str>, output_dir: &str) -> Result<()> {
    let profile = hardware::probe_hardware();
    let rule = rules::engine::match_rule(&profile)?;
    let config = generate::config_builder::build_config(engine, model_path, &rule)?;
    generate::write_outputs(&config, output_dir)?;
    println!("Generated config using rule: {}", rule.name);
    Ok(())
}

fn run_test(config_path: &str) -> Result<()> {
    let passed = validate::runner::run_test(config_path)?;
    if !passed {
        std::process::exit(1);
    }
    Ok(())
}

fn run_share(force: bool) -> Result<()> {
    let profile = hardware::probe_hardware();
    telemetry::share(&profile, force)
}
