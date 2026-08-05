use crate::metrics::types::Prediction;
use anyhow::Result;
use std::path::Path;

pub fn log_prediction(_prediction: &Prediction, _log_file: &Path) -> Result<()> {
    todo!("Task 2: implement logging")
}

pub fn load_predictions(_log_file: &Path) -> Result<Vec<Prediction>> {
    todo!("Task 2: implement loading")
}
