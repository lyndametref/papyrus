//! The document and decision types chosen for a generated configuration.

use std::collections::BTreeSet;

use crate::model::Config;

/// The document and decision types selected during initialization.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InitSelection {
    document_types: BTreeSet<String>,
    decision_types: BTreeSet<String>,
}

impl InitSelection {
    /// Selects every type declared by the Seed.
    #[cfg(test)]
    #[must_use]
    pub fn all(config: &Config) -> Self {
        Self {
            document_types: config.document_types.keys().cloned().collect(),
            decision_types: config.decision_types.keys().cloned().collect(),
        }
    }

    /// Selects no document or decision type.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Returns whether a document slug is selected.
    #[must_use]
    pub fn contains_document(&self, slug: &str) -> bool {
        self.document_types.contains(slug)
    }

    /// Returns whether a decision slug is selected.
    #[must_use]
    pub fn contains_decision(&self, slug: &str) -> bool {
        self.decision_types.contains(slug)
    }

    pub(crate) fn insert_document(&mut self, slug: String) {
        self.document_types.insert(slug);
    }

    pub(crate) fn insert_decision(&mut self, slug: String) {
        self.decision_types.insert(slug);
    }

    pub(crate) fn retain(&self, config: &mut Config) {
        config
            .document_types
            .retain(|slug, _| self.document_types.contains(slug));
        config
            .decision_types
            .retain(|slug, _| self.decision_types.contains(slug));
    }
}

#[cfg(test)]
mod tests {
    use super::InitSelection;
    use crate::test_support::seed_config;

    #[test]
    fn should_select_every_seed_entry_when_all_is_built() {
        let config = seed_config();
        let selection = InitSelection::all(&config);
        assert!(selection.contains_document("audit"));
        assert!(selection.contains_document("request"));
        assert!(selection.contains_decision("adr"));
        assert!(selection.contains_decision("bdr"));
    }

    #[test]
    fn should_keep_only_selected_types_when_retained() {
        let mut config = seed_config();
        let mut selection = InitSelection::none();
        selection.insert_document("audit".to_owned());
        selection.insert_decision("adr".to_owned());
        selection.retain(&mut config);
        assert!(config.document_types.contains_key("audit"));
        assert!(!config.document_types.contains_key("glossary"));
        assert!(config.decision_types.contains_key("adr"));
        assert!(!config.decision_types.contains_key("bdr"));
    }
}
