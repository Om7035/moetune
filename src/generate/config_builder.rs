use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::docker::render_docker_compose;
use super::shell::render_shell_script;
use super::powershell::render_powershell_script;
use crate::rules::engine::Rule;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunedConfig {
    pub engine: String,
    pub env_vars: HashMap<String, String>,
    pub startup_command: String,
    pub docker_compose_yaml: Option<String>,
    pub shell_script: String,
    pub powershell_script: Option<String>,
}

pub fn build_config(engine: &str, model_path: Option<&str>, rule: &Rule) -> Result<TunedConfig> {
    let mut env_vars = HashMap::new();
    env_vars.insert(
        "MOETUNE_PARALLEL_LOAD_THREADS".to_string(),
        rule.parallel_load_threads.to_string(),
    );
    env_vars.insert("MOETUNE_KV_CACHE_MB".to_string(), rule.kv_cache_mb.to_string());
    env_vars.insert(
        "MOETUNE_PREFETCH_EXPERTS".to_string(),
        rule.prefetch_experts.to_string(),
    );
    env_vars.insert("MOETUNE_PILOT_ENABLED".to_string(), rule.pilot_enabled.to_string());

    let model_arg = model_path.unwrap_or("/path/to/model.gguf");
    let startup_command = format!("{engine} --model \"{model_arg}\" --threads $MOETUNE_PARALLEL_LOAD_THREADS");

    let shell_script = render_shell_script(&rule.name, &env_vars, &startup_command)?;
    let docker_compose_yaml =
        render_docker_compose(&rule.name, engine, &env_vars, &startup_command, model_path)?;

    #[cfg(target_os = "windows")]
    let powershell_script = Some(render_powershell_script(&rule.name, &env_vars, &startup_command)?);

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
