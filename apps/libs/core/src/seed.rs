//! The Seed configuration compiled into the shared core library.

use crate::model::Config;

/// The Seed configuration file, embedded at build time.
pub const SEED_CONFIG: &str = include_str!("../seed/papyrus.config.yml");

/// Parses the embedded Seed configuration.
///
/// The build validates the same file, so a parse failure here indicates a
/// broken build rather than a user error.
///
/// # Errors
///
/// Returns the YAML error when the embedded document cannot be parsed.
pub fn seed_config() -> Result<Config, serde_yaml::Error> {
    serde_yaml::from_str(SEED_CONFIG)
}

#[cfg(test)]
mod tests {
    use crate::validation;

    #[test]
    fn should_embed_a_parseable_and_valid_seed() {
        let config = super::seed_config().expect("Seed must parse");
        validation::validate(&config).expect("Seed must validate");
        assert_eq!(config.document_types.len(), 9);
        assert_eq!(config.decision_types.len(), 2);
    }

    #[test]
    fn should_declare_no_enabled_key_or_implicit_status() {
        assert!(!super::SEED_CONFIG.contains("enabled:"));
        assert!(!super::SEED_CONFIG.contains("name: active"));
        assert!(!super::SEED_CONFIG.contains("name: archived"));
    }
}
