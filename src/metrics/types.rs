use crate::solve::types::RecommendedParams;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub params: RecommendedParams,
    pub predicted_tok_s: f64,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub struct Comparison {
    pub predicted_tok_s: f64,
    pub measured_tok_s: f64,
    pub error_pct: f32,
}

impl Comparison {
    pub fn new(predicted: f64, measured: f64) -> Self {
        let error_pct = if predicted == 0.0 {
            0.0
        } else {
            ((measured - predicted) / predicted * 100.0) as f32
        };
        Comparison {
            predicted_tok_s: predicted,
            measured_tok_s: measured,
            error_pct,
        }
    }
}

impl std::fmt::Display for Comparison {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let status = if self.error_pct.abs() <= 10.0 {
            "✓"
        } else if self.error_pct.abs() <= 20.0 {
            "⚠"
        } else {
            "✗"
        };
        write!(
            f,
            "Predicted: {:.2} tok/s | Measured: {:.2} tok/s | Error: {:+.1}% {}",
            self.predicted_tok_s, self.measured_tok_s, self.error_pct, status
        )
    }
}

#[derive(Debug, Clone)]
pub struct Sensitivity {
    pub param_name: String,
    pub delta: String,
    pub estimated_tok_s_change_pct: f32,
}
