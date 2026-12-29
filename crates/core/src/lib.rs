//! Core ADB runner, device health parsers, security auditing, and backup/restore.

/// Returns the crate name for basic workspace verification.
pub fn crate_name() -> &'static str {
    "cleandro-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_crate_name() {
        assert_eq!(crate_name(), "cleandro-core");
    }
}
