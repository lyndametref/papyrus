//! Projecting one configured document type into browser list rows.

use std::path::Path;

use papyrus_core::backlog::record::RecordError;
use papyrus_core::document::{DocumentRecord, DocumentRow, FieldValue, FormattedRecord};
use papyrus_core::model::{Config, RecordModel};

use crate::descriptor::Descriptor;

/// The place of one row in the shared list layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowKind {
    /// A row with no hierarchy, such as a simple or formatted record.
    Plain,
    /// A grouped-record group row that carries a toggle.
    Group,
    /// A read-only grouped-record member row owned by `group`.
    Member {
        /// Owning group identifier.
        group: String,
    },
}

/// One row of the shared list layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Record identifier.
    pub id: String,
    /// Record title.
    pub title: String,
    /// Labels when the record model carries them.
    pub labels: Option<Vec<String>>,
    /// Stored status value.
    pub status: String,
    /// Slot values in the descriptor's configured order.
    pub slots: Vec<String>,
    /// Place of the row in the shared layout.
    pub kind: RowKind,
}

/// Loads the active rows of `descriptor` in list order.
///
/// Archived records live in the type's `archive/` subfolder and are never read.
/// A formatted record carries no labels and no field values; a Markdown record
/// resolves each slot from its declared fields or its undeclared metadata.
///
/// # Errors
///
/// Returns [`RecordError::NotFound`] when the slug is not configured,
/// [`RecordError::Io`] when a record directory or file cannot be read, and
/// [`RecordError::Parse`] when a record is invalid.
pub fn load(
    project_root: &Path,
    config: &Config,
    descriptor: &Descriptor,
) -> Result<Vec<Row>, RecordError> {
    DocumentRow::list(project_root, config, &descriptor.slug)?
        .into_iter()
        .map(|row| hydrate(project_root, config, descriptor, row))
        .collect()
}

fn hydrate(
    project_root: &Path,
    config: &Config,
    descriptor: &Descriptor,
    row: DocumentRow,
) -> Result<Row, RecordError> {
    let kind = kind_for(&descriptor.model, &row.id);
    if descriptor.model == RecordModel::Formatted {
        let record = FormattedRecord::load(project_root, config, &descriptor.slug, &row.id)?;
        return Ok(Row {
            id: row.id,
            title: row.title,
            labels: None,
            status: record.status,
            slots: empty_slots(descriptor),
            kind,
        });
    }
    let record = DocumentRecord::load(project_root, config, &descriptor.slug, &row.id)?;
    let slots = descriptor
        .slots
        .iter()
        .map(|key| property(&record, key))
        .collect();
    Ok(Row {
        id: row.id,
        title: row.title,
        labels: row.labels,
        status: record.status.unwrap_or_default(),
        slots,
        kind,
    })
}

/// Classifies a row by its document model and identifier shape.
///
/// A grouped-record identifier without a dot names a group; a dotted identifier
/// names a member whose owning group is the part before the first dot.
fn kind_for(model: &RecordModel, id: &str) -> RowKind {
    if *model != RecordModel::Grouped {
        return RowKind::Plain;
    }
    match id.split_once('.') {
        Some((group, _)) => RowKind::Member {
            group: group.to_owned(),
        },
        None => RowKind::Group,
    }
}

fn empty_slots(descriptor: &Descriptor) -> Vec<String> {
    descriptor.slots.iter().map(|_| String::new()).collect()
}

fn property(record: &DocumentRecord, key: &str) -> String {
    if let Some(section) = record.sections.iter().find(|section| section.key == key) {
        return field_text(&section.value);
    }
    record
        .unknown
        .iter()
        .find(|(name, _)| name == key)
        .map_or_else(String::new, |(_, value)| yaml_text(value))
}

fn field_text(value: &FieldValue) -> String {
    match value {
        FieldValue::Empty => String::new(),
        FieldValue::Text(text) => text.clone(),
        FieldValue::List(items) => items.join(", "),
    }
}

pub(crate) fn yaml_text(value: &serde_yaml::Value) -> String {
    match value {
        serde_yaml::Value::Null => String::new(),
        serde_yaml::Value::String(text) => text.clone(),
        serde_yaml::Value::Sequence(items) => {
            items.iter().map(yaml_text).collect::<Vec<_>>().join(", ")
        }
        other => serde_yaml::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::property;
    use papyrus_core::document::{DocumentRecord, FieldValue, Section};

    fn record(sections: Vec<Section>, unknown: Vec<(String, serde_yaml::Value)>) -> DocumentRecord {
        DocumentRecord {
            id: "WGT-001".to_owned(),
            title: "Access review".to_owned(),
            status: Some("review".to_owned()),
            labels: vec!["alpha".to_owned()],
            references: Vec::new(),
            created_date: None,
            updated_date: None,
            group: None,
            sections,
            unknown,
            members: None,
        }
    }

    #[test]
    fn should_resolve_a_slot_from_a_declared_field() {
        let record = record(
            vec![Section {
                key: "owner".to_owned(),
                heading: "Owner".to_owned(),
                value: FieldValue::Text("platform".to_owned()),
            }],
            Vec::new(),
        );
        assert_eq!(property(&record, "owner"), "platform");
    }

    #[test]
    fn should_resolve_a_slot_from_undeclared_metadata() {
        let record = record(
            Vec::new(),
            vec![(
                "reviewer".to_owned(),
                serde_yaml::Value::String("ada".to_owned()),
            )],
        );
        assert_eq!(property(&record, "reviewer"), "ada");
    }

    #[test]
    fn should_render_an_empty_cell_for_a_missing_slot() {
        let record = record(Vec::new(), Vec::new());
        assert_eq!(property(&record, "reviewer"), "");
    }
}
