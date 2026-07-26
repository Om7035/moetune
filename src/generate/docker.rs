use anyhow::{Context as _, Result};
use std::collections::HashMap;
use tera::{Context, Tera};

const TEMPLATE: &str = include_str!("../../templates/docker-compose.yml.tera");

pub fn render_docker_compose(
    rule_name: &str,
    engine: &str,
    env_vars: &HashMap<String, String>,
    startup_command: &str,
    model_path: Option<&str>,
) -> Result<String> {
    let mut context = Context::new();
    context.insert("rule_name", rule_name);
    context.insert("engine", engine);
    context.insert("env_vars", env_vars);
    context.insert("startup_command", startup_command);
    context.insert("model_path", &model_path);

    Tera::one_off(TEMPLATE, &context, false).context("failed to render docker-compose.yml template")
}
