use crate::models::{
    AdPotential, Classification, PackageRule, RecommendedAction, RiskLevel, RuleFile, SafetyProfile,
};
use cleandro_core::models::PackageEntry;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors returned while loading or validating rule databases.
#[derive(Debug, Error)]
pub enum RulesError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid rule JSON in {file}: {source}")]
    InvalidJson {
        file: String,
        source: serde_json::Error,
    },

    #[error("Unsupported schema_version {0} in {1}")]
    UnsupportedSchema(u32, String),
}

/// Always-locked core package IDs (anti-brick safety guardrail).
pub const HARD_BLOCKED_PACKAGES: &[&str] = &[
    "android",
    "com.android.systemui",
    "com.android.settings",
    "com.android.phone",
    "com.android.server.telecom",
    "com.android.providers.telephony",
    "com.android.providers.settings",
    "com.google.android.gms",
    "com.android.vending",
    "com.google.android.webview",
    "com.sec.android.app.launcher",
    "com.sec.android.app.camera",
];

/// In-memory indexed rule engine combining curated JSON rules and local heuristics.
#[derive(Debug, Default)]
pub struct RuleEngine {
    rules: HashMap<String, PackageRule>,
}

impl RuleEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads every `*.json` file from a directory (e.g. `data/bloatware`).
    pub fn load_from_dir(dir: &Path) -> Result<Self, RulesError> {
        let mut engine = Self::new();
        let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
        entries.sort_by_key(|e| e.path());

        for entry in entries {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read_to_string(&path)?;
            let name = path.display().to_string();
            let file: RuleFile =
                serde_json::from_str(&raw).map_err(|source| RulesError::InvalidJson {
                    file: name.clone(),
                    source,
                })?;
            if file.schema_version != 1 {
                return Err(RulesError::UnsupportedSchema(file.schema_version, name));
            }
            for rule in file.packages {
                engine.rules.insert(rule.id.clone(), rule);
            }
        }
        Ok(engine)
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn get(&self, package_id: &str) -> Option<&PackageRule> {
        self.rules.get(package_id)
    }

    /// Classifies an installed package using curated rules + heuristic fallback.
    pub fn classify(
        &self,
        pkg: &PackageEntry,
        profile: SafetyProfile,
        lang: &str,
    ) -> Classification {
        let mut flags = Vec::new();
        if let Some(meta) = &pkg.meta {
            if meta.is_sideloaded() {
                flags.push("sideloaded".to_string());
            }
            if meta.is_regional_preload() {
                flags.push("regional_preload".to_string());
            }
        }
        if pkg.has_overlay_permission {
            flags.push("overlay_permission".to_string());
        }

        let is_hard_blocked = HARD_BLOCKED_PACKAGES.contains(&pkg.id.as_str());

        if let Some(rule) = self.rules.get(&pkg.id) {
            let blocked_by_profile = rule.blocked_in_profiles.iter().any(|p| p == profile.key());
            let locked = is_hard_blocked || rule.risk == RiskLevel::Critical || blocked_by_profile;
            return Classification {
                package_id: pkg.id.clone(),
                label: rule.label.clone(),
                category: rule.category.clone(),
                risk: if is_hard_blocked {
                    RiskLevel::Critical
                } else {
                    rule.risk
                },
                recommended_action: if locked {
                    RecommendedAction::Keep
                } else {
                    rule.recommended_action
                },
                ad_potential: rule.ad_potential,
                summary: rule.localized_summary(lang).to_string(),
                locked,
                from_database: true,
                flags,
            };
        }

        // Heuristic fallback for unknown packages (always conservative!)
        if is_hard_blocked {
            return Classification {
                package_id: pkg.id.clone(),
                label: pkg.id.clone(),
                category: "system_core".to_string(),
                risk: RiskLevel::Critical,
                recommended_action: RecommendedAction::Keep,
                ad_potential: AdPotential::None,
                summary: default_summary("critical_locked", lang).to_string(),
                locked: true,
                from_database: false,
                flags,
            };
        }

        let is_banking_or_gov_hint = is_sensitive_hint(&pkg.id);
        if is_banking_or_gov_hint && profile == SafetyProfile::ElderlyBanking {
            return Classification {
                package_id: pkg.id.clone(),
                label: pkg.id.clone(),
                category: "banking_gov".to_string(),
                risk: RiskLevel::Critical,
                recommended_action: RecommendedAction::Keep,
                ad_potential: AdPotential::None,
                summary: default_summary("protected_profile", lang).to_string(),
                locked: true,
                from_database: false,
                flags,
            };
        }

        let is_regional = pkg.meta.as_ref().is_some_and(|m| m.is_regional_preload());
        let is_sideload = pkg.meta.as_ref().is_some_and(|m| m.is_sideloaded());

        let (category, risk, action, ad_potential, summary_key) =
            if pkg.has_overlay_permission && !pkg.is_system {
                (
                    "review_overlay",
                    RiskLevel::Caution,
                    RecommendedAction::Review,
                    AdPotential::High,
                    "overlay_review",
                )
            } else if is_sideload {
                (
                    "sideloaded",
                    RiskLevel::Caution,
                    RecommendedAction::Review,
                    AdPotential::Low,
                    "sideload_review",
                )
            } else if is_regional {
                (
                    "regional_preload",
                    RiskLevel::Optional,
                    RecommendedAction::Review,
                    AdPotential::Medium,
                    "regional_review",
                )
            } else if pkg.is_system {
                (
                    "unknown_system",
                    RiskLevel::Caution,
                    RecommendedAction::Keep,
                    AdPotential::None,
                    "unknown_system",
                )
            } else {
                (
                    "user_app",
                    RiskLevel::Optional,
                    RecommendedAction::Keep,
                    AdPotential::Low,
                    "unknown_user",
                )
            };

        Classification {
            package_id: pkg.id.clone(),
            label: pkg.id.clone(),
            category: category.to_string(),
            risk,
            recommended_action: action,
            ad_potential,
            summary: default_summary(summary_key, lang).to_string(),
            locked: false,
            from_database: false,
            flags,
        }
    }
}

fn is_sensitive_hint(package_id: &str) -> bool {
    let lower = package_id.to_lowercase();
    lower.contains("knox")
        || lower.contains("biometrics")
        || lower.contains("authfw")
        || lower.contains("messaging")
        || lower.contains("dialer")
        || lower.contains("bank")
        || lower.contains("taspen")
        || lower.contains("bpjs")
        || lower.contains("brimo")
        || lower.contains("mandiri")
        || lower.contains("bca")
        || lower.contains("bni")
}

fn default_summary(key: &str, lang: &str) -> &'static str {
    match (key, lang) {
        ("critical_locked", "id") => "Paket inti sistem yang dikunci demi keamanan perangkat.",
        ("critical_locked", _) => "Core system package locked for device safety.",
        ("protected_profile", "id") => "Dilindungi oleh profil Aman Lansia & Perbankan.",
        ("protected_profile", _) => "Protected by the Elderly & Banking safety profile.",
        ("overlay_review", "id") => {
            "Memiliki izin overlay (tampil di atas aplikasi lain). Perlu diperiksa."
        }
        ("overlay_review", _) => {
            "Has overlay permission (draws over other apps). Review recommended."
        }
        ("sideload_review", "id") => {
            "Terpasang di luar Play Store (sideload). Pastikan Anda mengenali aplikasi ini."
        }
        ("sideload_review", _) => {
            "Installed outside Play Store (sideloaded). Verify you recognize this app."
        }
        ("regional_review", "id") => {
            "Terdeteksi di partisi preload/regional. Perlu diperiksa sebelum dinonaktifkan."
        }
        ("regional_review", _) => {
            "Detected in a regional preload partition. Review before disabling."
        }
        ("unknown_system", "id") => {
            "Paket sistem belum ada di database. Sebaiknya jangan disentuh."
        }
        ("unknown_system", _) => "Unknown system package not in database. Best left untouched.",
        ("unknown_user", "id") => "Aplikasi pihak ketiga yang terpasang oleh pengguna.",
        ("unknown_user", _) => "Third-party app installed by the user.",
        _ => "",
    }
}
