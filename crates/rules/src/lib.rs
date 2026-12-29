//! Bloatware rule database loader, validator, and risk classification engine.

/// Returns the crate name for basic workspace verification.
pub fn crate_name() -> &'static str {
    "cleandro-rules"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_crate_name() {
        assert_eq!(crate_name(), "cleandro-rules");
    }
}
