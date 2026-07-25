pub mod config_builder;
pub mod docker;
pub mod shell;

use anyhow::Result;
use std::fs;
use std::path::Path;

use config_builder::TunedConfig;

pub fn write_outputs(config: &TunedConfig, output_dir: &str) -> Result<()> {
    fs::create_dir_all(output_dir)?;

    let run_sh_path = Path::new(output_dir).join("run.sh");
    fs::write(&run_sh_path, &config.shell_script)?;

    if let Some(compose) = &config.docker_compose_yaml {
        let compose_path = Path::new(output_dir).join("docker-compose.yml");
        fs::write(compose_path, compose)?;
    }

    Ok(())
}
