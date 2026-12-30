//! Pure application state shared across UI screens and headless tests.

#![allow(dead_code)]

use crate::theme::ThemeMode;
use cleandro_core::models::{
    ConnectedDevice, DeviceProfile, FolderSize, HealthSnapshot, PackageEntry, SecurityAudit,
};
use cleandro_i18n::{Catalog, Language};
use cleandro_rules::{Classification, RiskLevel, RuleEngine, SafetyProfile};
use std::collections::BTreeSet;

/// Primary navigation sections of the Cleandro desktop shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Dashboard,
    Bloatware,
    Security,
    Backups,
    Logs,
    Settings,
}

impl Screen {
    pub const ALL: [Screen; 6] = [
        Screen::Dashboard,
        Screen::Bloatware,
        Screen::Security,
        Screen::Backups,
        Screen::Logs,
        Screen::Settings,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Screen::Dashboard => "nav.dashboard",
            Screen::Bloatware => "nav.bloatware",
            Screen::Security => "nav.security",
            Screen::Backups => "nav.backups",
            Screen::Logs => "nav.logs",
            Screen::Settings => "nav.settings",
        }
    }
}

/// Filter options on the Bloatware & Optimize screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RiskFilter {
    #[default]
    All,
    Only(RiskLevel),
}

/// Complete serializable-friendly state for Cleandro UI.
#[derive(Debug)]
pub struct AppState {
    pub screen: Screen,
    pub theme: ThemeMode,
    pub language: Language,
    pub profile: SafetyProfile,
    pub search_query: String,
    pub risk_filter: RiskFilter,
    pub devices: Vec<ConnectedDevice>,
    pub selected_serial: Option<String>,
    pub device_profile: Option<DeviceProfile>,
    pub health: Option<HealthSnapshot>,
    pub packages: Vec<PackageEntry>,
    pub classifications: Vec<Classification>,
    pub security_audit: SecurityAudit,
    pub storage_folders: Vec<FolderSize>,
    pub selected_packages: BTreeSet<String>,
    pub logs: Vec<String>,
    pub adb_source_label: String,
    pub confirm_modal_open: bool,
    pub catalog: Catalog,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Dashboard,
            theme: ThemeMode::Dark,
            language: Language::Id,
            profile: SafetyProfile::ElderlyBanking,
            search_query: String::new(),
            risk_filter: RiskFilter::All,
            devices: Vec::new(),
            selected_serial: None,
            device_profile: None,
            health: None,
            packages: Vec::new(),
            classifications: Vec::new(),
            security_audit: SecurityAudit::default(),
            storage_folders: Vec::new(),
            selected_packages: BTreeSet::new(),
            logs: Vec::new(),
            adb_source_label: "not-checked".to_string(),
            confirm_modal_open: false,
            catalog: Catalog::embedded().expect("embedded locales must be valid"),
        }
    }

    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalog.t(self.language, key)
    }

    pub fn push_log(&mut self, line: impl Into<String>) {
        self.logs.push(line.into());
        if self.logs.len() > 250 {
            let overflow = self.logs.len() - 250;
            self.logs.drain(0..overflow);
        }
    }

    /// Re-runs classification across all loaded packages whenever profile or language changes.
    pub fn reclassify(&mut self, engine: &RuleEngine) {
        let lang = self.language.code();
        self.classifications = self
            .packages
            .iter()
            .map(|p| engine.classify(p, self.profile, lang))
            .collect();
        // Drop selections that became locked under the new profile.
        let locked_ids: BTreeSet<&str> = self
            .classifications
            .iter()
            .filter(|c| c.locked)
            .map(|c| c.package_id.as_str())
            .collect();
        self.selected_packages
            .retain(|id| !locked_ids.contains(id.as_str()));
    }

    /// Returns filtered classifications matching the active risk filter and search query.
    pub fn filtered_classifications(&self) -> Vec<&Classification> {
        let q = self.search_query.trim().to_lowercase();
        self.classifications
            .iter()
            .filter(|c| match self.risk_filter {
                RiskFilter::All => true,
                RiskFilter::Only(level) => c.risk == level,
            })
            .filter(|c| {
                q.is_empty()
                    || c.package_id.to_lowercase().contains(&q)
                    || c.label.to_lowercase().contains(&q)
                    || c.category.to_lowercase().contains(&q)
            })
            .collect()
    }

    /// Returns high-priority actionable warnings for the Dashboard.
    pub fn health_warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        if let Some(h) = &self.health {
            if h.storage.used_pct >= 85 {
                warnings.push(format!(
                    "{}: {}% terpakai",
                    self.t("metric.storage"),
                    h.storage.used_pct
                ));
            }
            if let Some(days) = h.uptime_days
                && days >= 7
            {
                warnings.push(format!("{} ({days} hari)", self.t("device.uptime_warning")));
            }
        }
        warnings
    }

    /// Counts classifications per risk level for summary badges.
    pub fn risk_counts(&self) -> (usize, usize, usize, usize) {
        let (mut safe, mut opt, mut caution, mut critical) = (0, 0, 0, 0);
        for c in &self.classifications {
            match c.risk {
                RiskLevel::Safe => safe += 1,
                RiskLevel::Optional => opt += 1,
                RiskLevel::Caution => caution += 1,
                RiskLevel::Critical => critical += 1,
            }
        }
        (safe, opt, caution, critical)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
