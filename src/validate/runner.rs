use anyhow::{Context, Result};
use std::process::{Command, Stdio};
use std::time::Instant;

/// Runs the generated `run.sh --test` and reports whether the engine started
/// cleanly (a non-zero/137 exit typically indicates an OOM kill).
pub fn run_test(config_path: &str) -> Result<bool> {
    let start = Instant::now();
    let script = format!("{config_path}/run.sh");

    let status = Command::new("bash")
        .arg(&script)
        .arg("--test")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .status()
        .context("could not launch bash — on Windows, install Git Bash or WSL and ensure `bash` is on PATH")?;

    let elapsed = start.elapsed();
    if status.success() {
        println!("Test passed. TTFT: ~{}ms", elapsed.as_millis());
        Ok(true)
    } else {
        eprintln!("Test failed: engine exited with {status} (possible OOM).");
        Ok(false)
    }
}
