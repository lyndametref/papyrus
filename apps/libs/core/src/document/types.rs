//! The document record value types shared by loading and rendering.

/// One projected field value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// No stored value.
    Empty,
    /// A single text value, still carrying its Markdown source.
    Text(String),
    /// A list value.
    List(Vec<String>),
}

impl FieldValue {
    /// Returns whether the value is absent.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(text) => text.trim().is_empty(),
            Self::List(items) => items.is_empty(),
        }
    }
}

/// One declared field rendered as a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Stable field key.
    pub key: String,
    /// Display name used as the section heading.
    pub heading: String,
    /// Projected value.
    pub value: FieldValue,
}

/// One member shown on a grouped-record group view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// Member identifier.
    pub id: String,
    /// Member title.
    pub title: String,
}

/// A loaded `formatted-record` HTML document.
#[derive(Debug, Clone)]
pub struct FormattedRecord {
    /// Record identifier.
    pub id: String,
    /// Record title from the HTML `<title>` element.
    pub title: String,
    /// Stored state from the HTML metadata comment.
    pub status: String,
    /// Stored references from the HTML metadata comment.
    pub references: Vec<String>,
    /// The HTML document served unchanged by the browser single-record view.
    pub document: String,
}

/// One row in a document list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRow {
    /// Record identifier.
    pub id: String,
    /// Record title.
    pub title: String,
    /// Labels when the record model carries them; `None` for a formatted record.
    pub labels: Option<Vec<String>>,
    /// Stored status, when the record model carries it.
    pub status: Option<String>,
    /// Declared field values in field-sequence order.
    pub sections: Vec<Section>,
    /// Undeclared front-matter keys, shown read-only.
    pub unknown: Vec<(String, serde_yaml::Value)>,
}

/// A loaded Markdown document record.
#[derive(Debug, Clone)]
pub struct DocumentRecord {
    /// Record identifier.
    pub id: String,
    /// Record title.
    pub title: String,
    /// Stored status value.
    pub status: Option<String>,
    /// Stored labels.
    pub labels: Vec<String>,
    /// Stored references.
    pub references: Vec<String>,
    /// Creation date.
    pub created_date: Option<String>,
    /// Update date.
    pub updated_date: Option<String>,
    /// Owning group of a member record.
    pub group: Option<String>,
    /// Declared field sections in field-sequence order.
    pub sections: Vec<Section>,
    /// Undeclared front-matter keys, shown read-only.
    pub unknown: Vec<(String, serde_yaml::Value)>,
    /// Members of a group record, in identifier order; `None` for other roles.
    pub members: Option<Vec<Member>>,
}
