//! Configuration document model shared by `init`, the Seed, and validation.

use std::fmt;

use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The record model declared by a document type.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum RecordModel {
    /// One record per plain identifier with a Markdown body.
    #[default]
    Simple,
    /// Group and member records with independent field sequences.
    Grouped,
    /// One record per plain identifier with an HTML body.
    Formatted,
    /// A value outside the three supported models, reported by validation.
    Other(String),
}

impl RecordModel {
    fn as_str(&self) -> &str {
        match self {
            Self::Simple => "simple-record",
            Self::Grouped => "grouped-record",
            Self::Formatted => "formatted-record",
            Self::Other(value) => value,
        }
    }
}

impl fmt::Display for RecordModel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RecordModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(deserializer)?.as_str() {
            "simple-record" => Self::Simple,
            "grouped-record" => Self::Grouped,
            "formatted-record" => Self::Formatted,
            value => Self::Other(value.to_owned()),
        })
    }
}

impl Serialize for RecordModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// The kind of a declared content field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    /// Single-line text.
    Text,
    /// Multi-line text.
    Multiline,
    /// A list of values.
    List,
    /// A value outside the supported kinds, reported by validation.
    Other(String),
}

impl FieldKind {
    fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Multiline => "multiline",
            Self::List => "list",
            Self::Other(value) => value,
        }
    }
}

impl fmt::Display for FieldKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FieldKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(deserializer)?.as_str() {
            "text" => Self::Text,
            "multiline" => Self::Multiline,
            "list" => Self::List,
            value => Self::Other(value.to_owned()),
        })
    }
}

impl Serialize for FieldKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// A verb on which a field may be set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Verb {
    /// The create verb.
    Create,
    /// The edit verb.
    Edit,
    /// A value outside the supported verbs, reported by validation.
    Other(String),
}

impl Verb {
    fn as_str(&self) -> &str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
            Self::Other(value) => value,
        }
    }
}

impl fmt::Display for Verb {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Verb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(deserializer)?.as_str() {
            "create" => Self::Create,
            "edit" => Self::Edit,
            value => Self::Other(value.to_owned()),
        })
    }
}

impl Serialize for Verb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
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
    /// Attributes this version does not know, preserved for later writes.
    #[serde(
        default,
        flatten,
        skip_serializing_if = "serde_yaml::Mapping::is_empty"
    )]
    pub unknown: serde_yaml::Mapping,
}

/// A role field sequence for a `grouped-record`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Role {
    /// Fields of this role.
    #[serde(default)]
    pub fields: Vec<Field>,
    /// Attributes this version does not know, preserved for later writes.
    #[serde(
        default,
        flatten,
        skip_serializing_if = "serde_yaml::Mapping::is_empty"
    )]
    pub unknown: serde_yaml::Mapping,
}

/// A document-type entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DocumentType {
    /// The record model.
    #[serde(default)]
    pub model: RecordModel,
    /// Identifier prefix.
    #[serde(default)]
    pub prefix: String,
    /// Directory relative to the document root.
    #[serde(default)]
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
    /// Attributes this version does not know, preserved for later writes.
    #[serde(
        default,
        flatten,
        skip_serializing_if = "serde_yaml::Mapping::is_empty"
    )]
    pub unknown: serde_yaml::Mapping,
}

/// A decision-type entry.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DecisionType {
    /// Identifier prefix.
    #[serde(default)]
    pub prefix: String,
    /// Directory relative to the decision root.
    #[serde(default)]
    pub directory: String,
    /// Attributes this version does not know, preserved for later writes.
    #[serde(
        default,
        flatten,
        skip_serializing_if = "serde_yaml::Mapping::is_empty"
    )]
    pub unknown: serde_yaml::Mapping,
}

/// The complete Papyrus configuration document.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Project name written by `init`.
    #[serde(default)]
    pub project_name: String,
    /// Task identifier prefix.
    #[serde(default = "default_task_prefix")]
    pub task_prefix: String,
    /// Milestone identifier prefix.
    #[serde(default = "default_milestone_prefix")]
    pub milestone_prefix: String,
    /// Release identifier prefix.
    #[serde(default = "default_release_prefix")]
    pub release_prefix: String,
    /// Zero-padding width for identifiers.
    #[serde(default = "default_id_padding")]
    pub id_padding: u8,
    /// Root folder of the backlog records.
    #[serde(default)]
    pub backlog_directory: String,
    /// Root folder of the decision records.
    #[serde(default)]
    pub decision_directory: String,
    /// Root folder of the document records.
    #[serde(default)]
    pub doc_directory: String,
    /// Task workflow statuses.
    #[serde(default = "default_task_statuses")]
    pub statuses: Vec<StatusPair>,
    /// Status a new task starts at.
    #[serde(default = "default_status")]
    pub default_status: String,
    /// Document types keyed by slug.
    #[serde(default)]
    pub document_types: IndexMap<String, DocumentType>,
    /// Decision types keyed by slug.
    #[serde(default)]
    pub decision_types: IndexMap<String, DecisionType>,
    /// Attributes this version does not know, preserved for later writes.
    #[serde(
        default,
        flatten,
        skip_serializing_if = "serde_yaml::Mapping::is_empty"
    )]
    pub unknown: serde_yaml::Mapping,
}

fn default_task_prefix() -> String {
    "TASK".to_owned()
}

fn default_milestone_prefix() -> String {
    "MS".to_owned()
}

fn default_release_prefix() -> String {
    "REL".to_owned()
}

fn default_id_padding() -> u8 {
    3
}

fn default_task_statuses() -> Vec<StatusPair> {
    vec![
        StatusPair {
            name: "ToDo".to_owned(),
            verb: "todo".to_owned(),
        },
        StatusPair {
            name: "In-Progress".to_owned(),
            verb: "start".to_owned(),
        },
        StatusPair {
            name: "Done".to_owned(),
            verb: "done".to_owned(),
        },
    ]
}

fn default_status() -> String {
    "ToDo".to_owned()
}
