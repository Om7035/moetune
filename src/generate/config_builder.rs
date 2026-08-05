use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::docker::render_docker_compose;
use super::shell::render_shell_script;
use super::powershell::render_powershell_script;
use crate::solve::types::RecommendedParams;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunedConfig {
    pub engine: String,
    pub env_vars: HashMap<String, String>,
    pub startup_command: String,
    pub docker_compose_yaml: Option<String>,
    pub shell_script: String,
    pub powershell_script: Option<String>,
}

pub fn build_config(engine: &str, model_path: Option<&str>, params: &RecommendedParams) -> Result<TunedConfig> {
    let mut env_vars = HashMap::new();

    let model_arg = model_path.unwrap_or("/path/to/model.gguf");

    // Build startup command with solver-recommended parameters
    let cli_args = params.to_cli_args().join(" ");
    let startup_command = format!("{engine} --model \"{model_arg}\" {cli_args}");

    let shell_script = render_shell_script("solver-optimized", &env_vars, &startup_command)?;
    let docker_compose_yaml =
        render_docker_compose("solver-optimized", engine, &env_vars, &startup_command, model_path)?;

    #[cfg(target_os = "windows")]
    let powershell_script = Some(render_powershell_script("solver-optimized", &env_vars, &startup_command)?);

    #[cfg(not(target_os = "windows"))]
    let powershell_script = None;

    Ok(TunedConfig {
        engine: engine.to_string(),
        env_vars,
        startup_command,
        docker_compose_yaml: Some(docker_compose_yaml),
        shell_script,
        powershell_script,
    })
}
