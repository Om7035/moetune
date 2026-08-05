use anyhow::{Context as _, Result};
use std::collections::HashMap;
use tera::{Context, Tera};

const TEMPLATE: &str = include_str!("../../templates/run.ps1.tera");

pub fn render_powershell_script(
    rule_name: &str,
    env_vars: &HashMap<String, String>,
    startup_command: &str,
) -> Result<String> {
    let mut context = Context::new();
    context.insert("rule_name", rule_name);
    context.insert("env_vars", env_vars);
    context.insert("startup_command", startup_command);

    Tera::one_off(TEMPLATE, &context, false).context("failed to render run.ps1 template")
}
