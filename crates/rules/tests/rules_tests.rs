use cleandro_core::models::{PackageEntry, PackageMeta};
use cleandro_rules::{AdPotential, RecommendedAction, RiskLevel, RuleEngine, SafetyProfile};
use std::path::Path;

fn data_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("data")
        .join("bloatware")
        .leak()
}

fn pkg(id: &str, is_system: bool) -> PackageEntry {
    PackageEntry {
        id: id.to_string(),
        is_system,
        is_enabled: true,
        has_overlay_permission: false,
        meta: None,
    }
}

#[test]
fn loads_all_curated_databases_cleanly() {
    let engine = RuleEngine::load_from_dir(data_dir()).expect("rule database must be valid JSON");
    assert!(
        engine.len() >= 180,
        "expected >= 180 curated rules, got {}",
        engine.len()
    );
    // Spot check major Indonesian OEMs & banking whitelist
    assert!(engine.get("com.aura.oobe.samsung.gl").is_some());
    assert!(engine.get("com.miui.msa.global").is_some());
    assert!(engine.get("com.heytap.market").is_some());
    assert!(engine.get("com.bbk.appstore").is_some());
    assert!(engine.get("com.transsion.ahagames").is_some());
    assert!(engine.get("com.srin.indramayu").is_some());
    assert!(engine.get("com.bca").is_some());
    assert!(engine.get("id.bmri.livin").is_some());
    assert!(engine.get("id.go.kemkes.satusehat").is_some());
}

#[test]
fn locks_critical_and_banking_apps_in_elderly_profile() {
    let engine = RuleEngine::load_from_dir(data_dir()).unwrap();

    let sysui = engine.classify(
        &pkg("com.android.systemui", true),
        SafetyProfile::Aggressive,
        "id",
    );
    assert_eq!(sysui.risk, RiskLevel::Critical);
    assert!(sysui.locked);

    let taspen = engine.classify(
        &pkg("com.taspen.tcds", false),
        SafetyProfile::ElderlyBanking,
        "id",
    );
    assert_eq!(taspen.risk, RiskLevel::Critical);
    assert!(taspen.locked);

    let hiya = engine.classify(
        &pkg("com.hiya.star", true),
        SafetyProfile::ElderlyBanking,
        "id",
    );
    assert!(hiya.locked);
    assert_eq!(hiya.recommended_action, RecommendedAction::Keep);
}

#[test]
fn flags_known_adware_and_unknown_sideloads_accurately() {
    let engine = RuleEngine::load_from_dir(data_dir()).unwrap();

    let appcloud = engine.classify(
        &pkg("com.aura.oobe.samsung.gl", true),
        SafetyProfile::ElderlyBanking,
        "id",
    );
    assert_eq!(appcloud.risk, RiskLevel::Safe);
    assert_eq!(appcloud.ad_potential, AdPotential::High);
    assert!(!appcloud.locked);

    let mut oxied = pkg("com.oxied.app", false);
    oxied.meta = Some(PackageMeta {
        id: "com.oxied.app".to_string(),
        installer: Some("com.google.android.packageinstaller".to_string()),
        ..Default::default()
    });
    let res = engine.classify(&oxied, SafetyProfile::ElderlyBanking, "id");
    assert_eq!(res.category, "sideloaded");
    assert_eq!(res.risk, RiskLevel::Caution);
    assert!(res.flags.contains(&"sideloaded".to_string()));
}

#[test]
fn unknown_system_package_defaults_to_keep() {
    let engine = RuleEngine::load_from_dir(data_dir()).unwrap();
    let unknown = engine.classify(
        &pkg("com.vendor.secret.daemon", true),
        SafetyProfile::Balanced,
        "en",
    );
    assert_eq!(unknown.risk, RiskLevel::Caution);
    assert_eq!(unknown.recommended_action, RecommendedAction::Keep);
    assert!(!unknown.from_database);
}

#[test]
fn database_has_no_duplicate_ids_and_required_bilingual_fields() {
    let mut seen = std::collections::HashSet::new();
    for entry in std::fs::read_dir(data_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        let file: cleandro_rules::RuleFile = serde_json::from_str(&raw).unwrap();
        for rule in file.packages {
            assert!(
                seen.insert(rule.id.clone()),
                "duplicate package rule id '{}' found in {}",
                rule.id,
                path.display()
            );
            assert!(!rule.label.trim().is_empty(), "empty label for {}", rule.id);
            assert!(
                rule.summary.get("id").is_some_and(|s| !s.trim().is_empty()),
                "missing summary.id for {}",
                rule.id
            );
            assert!(
                rule.summary.get("en").is_some_and(|s| !s.trim().is_empty()),
                "missing summary.en for {}",
                rule.id
            );
        }
    }
}
