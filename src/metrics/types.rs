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

#[derive(Debug, Clone)]
pub struct Sensitivity {
    pub param_name: String,
    pub delta: String,
    pub estimated_tok_s_change_pct: f32,
}
