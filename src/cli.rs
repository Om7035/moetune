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
}
