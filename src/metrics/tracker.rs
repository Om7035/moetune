use crate::metrics::types::{Prediction, Comparison};
use anyhow::{Result, Context};
use std::path::Path;
use std::fs::{OpenOptions, read_to_string};
use std::io::Write;

pub fn log_prediction(prediction: &Prediction, log_file: &Path) -> Result<()> {
    let json = serde_json::to_string(prediction)?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file)
        .context("failed to open log file")?;
    writeln!(file, "{}", json)?;
    Ok(())
}

pub fn load_predictions(log_file: &Path) -> Result<Vec<Prediction>> {
    if !log_file.exists() {
        return Ok(vec![]);
    }
    let content = read_to_string(log_file)?;
    let mut predictions = vec![];
    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Prediction>(line) {
            Ok(pred) => predictions.push(pred),
            Err(_) => {
                // Silently skip malformed lines (defensive)
                eprintln!("warning: skipped malformed prediction in log");
            }
        }
    }
    Ok(predictions)
}

pub fn compare(predicted_tok_s: f64, measured_tok_s: f64) -> Comparison {
    Comparison::new(predicted_tok_s, measured_tok_s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solve::types::RecommendedParams;

    fn temp_log_file() -> (tempfile::NamedTempFile, std::path::PathBuf) {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let path = temp.path().to_path_buf();
        (temp, path)
    }

    #[test]
    fn test_log_and_load_single() {
        let (_temp, path) = temp_log_file();
        let pred = Prediction {
            params: RecommendedParams {
                n_cpu_moe: 0,
                n_gpu_layers: 28,
                threads: 8,
            },
            predicted_tok_s: 4.2,
            timestamp: "2026-08-05T12:00:00Z".to_string(),
        };
        log_prediction(&pred, &path).unwrap();
        let loaded = load_predictions(&path).unwrap();
        assert_eq!(loaded.len(), 1);
        assert!((loaded[0].predicted_tok_s - 4.2).abs() < 0.01);
    }

    #[test]
    fn test_load_empty_file() {
        let (_temp, path) = temp_log_file();
        let loaded = load_predictions(&path).unwrap();
        assert_eq!(loaded.len(), 0);
    }

    #[test]
    fn test_load_nonexistent_file() {
        let path = std::path::PathBuf::from("/tmp/nonexistent_moetune_log.json");
        let loaded = load_predictions(&path).unwrap();
        assert_eq!(loaded.len(), 0); // Should not error
    }

    #[test]
    fn test_multiple_predictions() {
        let (_temp, path) = temp_log_file();
        for i in 0..3 {
            let pred = Prediction {
                params: RecommendedParams {
                    n_cpu_moe: i as u32,
                    n_gpu_layers: 28,
                    threads: 8,
                },
                predicted_tok_s: 4.0 + i as f64 * 0.1,
                timestamp: format!("2026-08-05T12:00:{:02}Z", i),
            };
            log_prediction(&pred, &path).unwrap();
        }
        let loaded = load_predictions(&path).unwrap();
        assert_eq!(loaded.len(), 3);
    }

    #[test]
    fn test_skip_malformed_json() {
        let (_temp, path) = temp_log_file();
        // Write a valid prediction
        let pred = Prediction {
            params: RecommendedParams {
                n_cpu_moe: 0,
                n_gpu_layers: 28,
                threads: 8,
            },
            predicted_tok_s: 4.2,
            timestamp: "2026-08-05T12:00:00Z".to_string(),
        };
        log_prediction(&pred, &path).unwrap();
        // Append malformed JSON
        let mut file = OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(file, "{{invalid json}}").unwrap();
        // Load should return only the valid one
        let loaded = load_predictions(&path).unwrap();
        assert_eq!(loaded.len(), 1); // Malformed skipped
    }

    #[test]
    fn test_comparison_exact_match() {
        let cmp = compare(4.0, 4.0);
        assert_eq!(cmp.error_pct, 0.0);
    }

    #[test]
    fn test_comparison_positive_error() {
        let cmp = compare(4.0, 4.4);
        assert!((cmp.error_pct - 10.0).abs() < 0.1);
    }

    #[test]
    fn test_comparison_negative_error() {
        let cmp = compare(4.0, 3.6);
        assert!((cmp.error_pct - (-10.0)).abs() < 0.1);
    }

    #[test]
    fn test_comparison_zero_predicted() {
        let cmp = compare(0.0, 5.0);
        assert_eq!(cmp.error_pct, 0.0); // Edge case: return 0%
    }

    #[test]
    fn test_comparison_display() {
        let cmp = compare(4.0, 4.0);
        let s = cmp.to_string();
        assert!(s.contains("✓")); // Status should show success
        assert!(s.contains("0.0%"));
    }
}
