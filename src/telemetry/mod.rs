pub mod anonymizer;

use anyhow::Result;

use crate::hardware::HardwareProfile;
use anonymizer::anonymize;

const SHARE_ENDPOINT: &str = "https://api.moetune.dev/v1/share";

/// Opt-in: POSTs an anonymized hardware profile to help tune community rules.
pub fn share(profile: &HardwareProfile, _force: bool) -> Result<()> {
    let anonymized = anonymize(profile);
    let client = reqwest::blocking::Client::new();
    let response = client.post(SHARE_ENDPOINT).json(&anonymized).send();

    match response {
        Ok(resp) if resp.status().is_success() => {
            println!("Shared anonymized hardware profile. Thanks!");
        }
        Ok(resp) => {
            eprintln!("Share failed: server returned {}", resp.status());
        }
        Err(e) => {
            eprintln!("Share failed: {e}");
        }
    }
    Ok(())
}
