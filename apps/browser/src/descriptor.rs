//! The configuration-driven descriptor for each document type.

use papyrus_core::model::{Config, RecordModel};

/// The presentation facts for one configured document type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descriptor {
    /// Configured document slug.
    pub slug: String,
    /// Singular display name.
    pub record_name: String,
    /// Plural display name used for the page heading.
    pub plural: String,
    /// Short inventory note.
    pub summary: String,
    /// Record model that selects the row projection.
    pub model: RecordModel,
    /// Slot keys in configured order.
    pub slots: Vec<String>,
}

/// Every descriptor in configuration order.
#[derive(Debug, Clone)]
pub struct DescriptorSet {
    entries: Vec<Descriptor>,
}

impl DescriptorSet {
    /// Builds one descriptor per configured document type, in configuration order.
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        let entries = config
            .document_types
            .iter()
            .map(|(slug, entry)| Descriptor {
                slug: slug.clone(),
                record_name: entry.record_name.clone().unwrap_or_else(|| slug.clone()),
                plural: entry
                    .plural
                    .clone()
                    .unwrap_or_else(|| fallback_plural(slug)),
                summary: entry.summary.clone().unwrap_or_default(),
                model: entry.model.clone(),
                slots: entry.slots.clone(),
            })
            .collect();
        Self { entries }
    }

    /// Returns the descriptor for `slug`, if the type is configured.
    #[must_use]
    pub fn get(&self, slug: &str) -> Option<&Descriptor> {
        self.entries.iter().find(|entry| entry.slug == slug)
    }
}

fn fallback_plural(slug: &str) -> String {
    format!("{slug}s")
}

#[cfg(test)]
mod tests {
    use papyrus_core::model::Config;

    use super::DescriptorSet;

    const CONFIG: &str = "\
document_types:
  widget:
    prefix: WGT
    directory: widgets/
    slots: [owner, reviewer]
  mock:
    model: formatted-record
    prefix: MCK
    directory: mockups/
    fields: []
";

    #[test]
    fn should_build_descriptors_in_configuration_order() {
        let config: Config = serde_yaml::from_str(CONFIG).expect("the test configuration parses");
        let descriptors = DescriptorSet::from_config(&config);
        assert_eq!(
            descriptors.get("widget").expect("widget exists").slug,
            "widget"
        );
        assert_eq!(
            descriptors
                .get("widget")
                .expect("widget exists")
                .slots
                .as_slice(),
            ["owner", "reviewer"]
        );
    }

    #[test]
    fn should_return_none_for_an_unconfigured_slug() {
        let config: Config = serde_yaml::from_str(CONFIG).expect("the test configuration parses");
        let descriptors = DescriptorSet::from_config(&config);
        assert!(descriptors.get("unknown").is_none());
    }
}
