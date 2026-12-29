//! Bloatware rule database loader, validator, and risk classification engine.

pub mod engine;
pub mod models;

pub use engine::{HARD_BLOCKED_PACKAGES, RuleEngine, RulesError};
pub use models::*;

/// Returns the crate name for basic workspace verification.
pub fn crate_name() -> &'static str {
    "cleandro-rules"
}
