use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Safety level assigned to a package by the database or heuristic engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// Adware, auto-installer, telemetry, or promo safe to disable.
    Safe,
    /// Optional feature or ecosystem app that may be disabled if unused.
    Optional,
    /// Has side effects or useful safety benefits (e.g. spam filter, OTA store).
    Caution,
    /// Core OS, OTP, banking, camera/biometrics — locked from accidental removal.
    Critical,
}

/// Default action suggested by a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendedAction {
    Disable,
    Keep,
    Review,
}

/// Estimated ad/notification annoyance potential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdPotential {
    None,
    Low,
    Medium,
    High,
}

/// Active safety profile used to protect critical categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyProfile {
    ElderlyBanking,
    Balanced,
    Aggressive,
}

impl SafetyProfile {
    pub fn key(self) -> &'static str {
        match self {
            SafetyProfile::ElderlyBanking => "elderly_banking",
            SafetyProfile::Balanced => "balanced",
            SafetyProfile::Aggressive => "aggressive",
        }
    }
}

/// Single JSON bloatware rule file (`data/bloatware/*.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleFile {
    pub schema_version: u32,
    pub brand: String,
    pub region_tags: Vec<String>,
    pub packages: Vec<PackageRule>,
}

/// Curated entry describing one Android package.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRule {
    pub id: String,
    pub label: String,
    pub category: String,
    pub risk: RiskLevel,
    pub recommended_action: RecommendedAction,
    pub ad_potential: AdPotential,
    pub summary: BTreeMap<String, String>,
    #[serde(default)]
    pub blocked_in_profiles: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
}

impl PackageRule {
    /// Returns localized summary with fallback: requested lang -> `en` -> `id` -> any.
    pub fn localized_summary(&self, lang: &str) -> &str {
        self.summary
            .get(lang)
            .or_else(|| self.summary.get("en"))
            .or_else(|| self.summary.get("id"))
            .or_else(|| self.summary.values().next())
            .map(String::as_str)
            .unwrap_or("")
    }
}

/// Classification output returned for an installed device package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Classification {
    pub package_id: String,
    pub label: String,
    pub category: String,
    pub risk: RiskLevel,
    pub recommended_action: RecommendedAction,
    pub ad_potential: AdPotential,
    pub summary: String,
    pub locked: bool,
    pub from_database: bool,
    pub flags: Vec<String>,
}
