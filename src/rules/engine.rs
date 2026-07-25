use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

use super::embedded_rules::DEFAULT_RULES;
use crate::hardware::HardwareProfile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: u32,
    pub priority: u32,
    pub name: String,

    pub min_ram_gb: u16,
    pub max_ram_gb: u16,
    pub min_disk_iops: u64,
    pub min_vram_mb: u64,
    pub allowed_archs: Vec<String>,

    pub pilot_enabled: bool,
    pub parallel_load_threads: u8,
    pub kv_cache_mb: u32,
    pub prefetch_experts: u8,
    pub notes: String,
}

fn matches(rule: &Rule, profile: &HardwareProfile) -> bool {
    if profile.ram_gb < rule.min_ram_gb {
        return false;
    }
    if rule.max_ram_gb != 0 && profile.ram_gb > rule.max_ram_gb {
        return false;
    }
    if profile.disk_random_read_iops < rule.min_disk_iops {
        return false;
    }
    if profile.vram_mb < rule.min_vram_mb {
        return false;
    }
    if !rule.allowed_archs.is_empty() && !rule.allowed_archs.contains(&profile.arch) {
        return false;
    }
    true
}

/// Picks the highest-priority rule whose conditions the hardware profile satisfies.
pub fn match_rule(profile: &HardwareProfile) -> Result<Rule> {
    let rules: Vec<Rule> = serde_json::from_str(DEFAULT_RULES)?;

    let best = rules
        .into_iter()
        .filter(|r| matches(r, profile))
        .max_by_key(|r| r.priority);

    match best {
        Some(rule) => Ok(rule),
        None => bail!("no rule matched hardware profile"),
    }
}
