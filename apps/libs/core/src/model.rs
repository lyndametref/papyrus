//! Configuration document model shared by `init`, the Seed, and validation.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// The record model declared by a document type.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum RecordModel {
    /// One record per plain identifier with a Markdown body.
    #[default]
    #[serde(rename = "simple-record")]
    Simple,
    /// Group and member records with independent field sequences.
    #[serde(rename = "grouped-record")]
    Grouped,
    /// One record per plain identifier with an HTML body.
    #[serde(rename = "formatted-record")]
    Formatted,
}

/// The kind of a declared content field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    /// Single-line text.
    Text,
    /// Multi-line text.
    Multiline,
    /// A list of values.
    List,
}

/// A verb on which a field may be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verb {
    /// The create verb.
    Create,
    /// The edit verb.
    Edit,
}

/// A workflow status name and the verb that sets it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct StatusPair {
    /// The status value stored on a record.
    pub name: String,
    /// The command verb that sets the status.
    pub verb: String,
}

/// One content field in a document-type field sequence.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Field {
    /// Stable field key.
    pub key: String,
    /// Optional body heading; without one the field is front-matter data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// CLI option name, derived from the key when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    /// Presentation name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Field storage kind.
    pub kind: FieldKind,
    /// Whether the field must be supplied on create.
    #[serde(default)]
    pub required: bool,
    /// Verbs on which the field may be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verbs: Option<Vec<Verb>>,
    /// Presentation help text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    /// Allowed values or the `record-ids` restriction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<serde_yaml::Value>,
}

/// A role field sequence for a `grouped-record`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Role {
    /// Fields of this role.
    #[serde(default)]
    pub fields: Vec<Field>,
}

/// A document-type entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DocumentType {
    /// The record model.
    #[serde(default)]
    pub model: RecordModel,
    /// Identifier prefix.
    pub prefix: String,
    /// Directory relative to the document root.
    pub directory: String,
    /// Singular display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_name: Option<String>,
    /// Plural display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plural: Option<String>,
    /// Short inventory note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Custom workflow statuses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statuses: Option<Vec<StatusPair>>,
    /// Status a new record starts at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_status: Option<String>,
    /// Extra list columns rendered for this type.
    #[serde(default)]
    pub slots: Vec<String>,
    /// Top-level field sequence; absent means the model default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<Field>>,
    /// Group role for a `grouped-record`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Role>,
    /// Member role for a `grouped-record`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<Role>,
    /// Values written on create when a field is absent.
    #[serde(default)]
    pub field_defaults: IndexMap<String, serde_yaml::Value>,
}

/// A decision-type entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DecisionType {
    /// Identifier prefix.
    pub prefix: String,
    /// Directory relative to the decision root.
    pub directory: String,
}

/// The complete Papyrus configuration document.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Project name written by `init`.
    pub project_name: String,
    /// Task identifier prefix.
    pub task_prefix: String,
    /// Milestone identifier prefix.
    pub milestone_prefix: String,
    /// Release identifier prefix.
    pub release_prefix: String,
    /// Zero-padding width for identifiers.
    pub id_padding: u8,
    /// Root folder of the backlog records.
    pub backlog_directory: String,
    /// Root folder of the decision records.
    pub decision_directory: String,
    /// Root folder of the document records.
    pub doc_directory: String,
    /// Task workflow statuses.
    #[serde(default)]
    pub statuses: Vec<StatusPair>,
    /// Status a new task starts at.
    pub default_status: String,
    /// Document types keyed by slug.
    #[serde(default)]
    pub document_types: IndexMap<String, DocumentType>,
    /// Decision types keyed by slug.
    #[serde(default)]
    pub decision_types: IndexMap<String, DecisionType>,
}
