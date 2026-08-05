pub mod config_builder;
pub mod docker;
pub mod shell;
pub mod powershell;

use anyhow::Result;
use std::fs;
use std::path::Path;

use config_builder::TunedConfig;

pub fn write_outputs(config: &TunedConfig, output_dir: &str) -> Result<()> {
    fs::create_dir_all(output_dir)?;

    // Write the appropriate shell script based on OS
    #[cfg(target_os = "windows")]
    {
        if let Some(ps1) = &config.powershell_script {
            let ps1_path = Path::new(output_dir).join("run.ps1");
            fs::write(&ps1_path, ps1)?;
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let sh_path = Path::new(output_dir).join("run.sh");
        fs::write(&sh_path, &config.shell_script)?;
    }

    if let Some(compose) = &config.docker_compose_yaml {
        let compose_path = Path::new(output_dir).join("docker-compose.yml");
        fs::write(compose_path, compose)?;
    }

    Ok(())
}
