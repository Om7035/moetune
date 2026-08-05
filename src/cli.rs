use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "moetune")]
#[command(about = "Hardware autotuner for local MoE AI models", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Profile the current system and print hardware JSON
    Profile {
        /// Output raw JSON to stdout
        #[arg(long)]
        json: bool,
    },

    /// Generate an optimized config based on the current hardware
    Generate {
        /// Engine target: "llamacpp" (default)
        #[arg(short, long, default_value = "llamacpp")]
        engine: String,

        /// Path to the model file (used in the generated script)
        #[arg(short, long)]
        model_path: Option<String>,

        /// Output directory for the generated files
        #[arg(short, long, default_value = "./")]
        output_dir: String,
    },

    /// Validate generated config
    Test {
        /// Path to the config file or directory
        #[arg(short, long)]
        config_path: String,
    },

    /// Tune parameters by measuring real tok/s
    Tune {
        /// Path to the GGUF model file
        #[arg(short, long)]
        model: std::path::PathBuf,

        /// Output directory for results (optional)
        #[arg(short, long)]
        output_dir: Option<std::path::PathBuf>,
    },

    /// Compare predicted vs measured tok/s
    Compare {
        /// Path to the GGUF model
        #[arg(short, long)]
        model: std::path::PathBuf,

        /// Measured tok/s from actual run
        #[arg(short, long)]
        measured_tok_s: f64,
    },

    /// Explain why parameters are optimal
    Explain {
        /// Path to the GGUF model
        #[arg(short, long)]
        model: std::path::PathBuf,
    },
}
