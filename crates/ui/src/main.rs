fn main() {
    println!(
        "Cleandro v{} — {} / {} / {} languages ready (Rune UI wired in Batch 4)",
        env!("CARGO_PKG_VERSION"),
        cleandro_core::crate_name(),
        cleandro_rules::crate_name(),
        cleandro_i18n::Language::ALL.len(),
    );
}
