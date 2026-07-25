use std::collections::HashMap;
use tera::{Context, Tera};

const TEMPLATE: &str = include_str!("../../templates/run.sh.tera");

pub fn render_shell_script(
    rule_name: &str,
    env_vars: &HashMap<String, String>,
    startup_command: &str,
) -> String {
    let mut context = Context::new();
    context.insert("rule_name", rule_name);
    context.insert("env_vars", env_vars);
    context.insert("startup_command", startup_command);

    Tera::one_off(TEMPLATE, &context, false).unwrap_or_else(|_| startup_command.to_string())
}
