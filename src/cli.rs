use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "moetune")]
#[command(about = "Hardware autotuner for local MoE AI models", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging (e.g., RUST_LOG=debug)
    #[arg(short, long, global = true)]
    pub verbose: bool,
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
        /// Engine target: "colibri" or "llamacpp"
        #[arg(short, long, default_value = "colibri")]
        engine: String,

        /// Path to the model file (used in the generated script)
        #[arg(short, long)]
        model_path: Option<String>,

        /// Output directory for the generated files
        #[arg(short, long, default_value = "./")]
        output_dir: String,
    },

    /// Run a 50-token validation test on the generated config
    Test {
        /// Path to the config file or directory
        #[arg(short, long)]
        config_path: String,
    },

    /// (Opt-in) Anonymously share hardware profile to improve community rules
    Share {
        /// Force upload even if already uploaded
        #[arg(long)]
        force: bool,
    },
}
