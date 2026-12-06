//! Loading one document record and projecting its declared fields.

use std::fs;
use std::path::{Path, PathBuf};

use super::types::DocumentRecord;
use crate::backlog::record::{OutputFormat, RecordError, is_identifier, locate_record};
use crate::model::{Config, DocumentType, Field, RecordModel};

/// The role of one record in its document model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Simple,
    Group,
    Member,
}

impl DocumentRecord {
    /// Loads one document record from its configured directory, falling back
    /// to that directory's `archive/` subfolder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the type is not configured with a
    /// Markdown model, the identifier does not match the type's shape, or the
    /// file does not exist. Returns [`RecordError::Io`] when a file cannot be
    /// read and [`RecordError::Parse`] when the front matter is invalid.
    pub fn load(
        project_root: &Path,
        config: &Config,
        slug: &str,
        id: &str,
    ) -> Result<Self, RecordError> {
        let entry = document_entry(config, slug, id)?;
        let role = role_for(entry, id).ok_or_else(|| not_found(id))?;
        let text = read_document(project_root, config, entry, id, "md")?;
        let (general, mut mapping, body) = super::front_matter::parse(&text)?;
        let fields = fields_for(entry, role);
        let simple_content = is_default_content(entry);
        let (sections, unknown) =
            super::projection::project(fields, &mut mapping, body, simple_content);
        let members = match role {
            Role::Group => Some(super::members::load(project_root, config, entry, id)?),
            Role::Simple | Role::Member => None,
        };
        Ok(Self {
            id: general.id,
            title: general.title,
            status: general.status,
            labels: general.labels,
            references: general.references,
            created_date: general.created_date,
            updated_date: general.updated_date,
            group: general.group,
            sections,
            unknown,
            members,
        })
    }

    /// Renders the record as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, format: OutputFormat, style: bool) -> Result<String, RecordError> {
        super::render::render(self, format, style)
    }
}

fn fields_for(entry: &DocumentType, role: Role) -> &[Field] {
    match role {
        Role::Member => entry.member.as_ref().map_or(&[], |role| &role.fields),
        Role::Group => entry.group.as_ref().map_or(&[], |role| &role.fields),
        Role::Simple => entry.fields.as_deref().unwrap_or(&[]),
    }
}

fn is_default_content(entry: &DocumentType) -> bool {
    entry.model == RecordModel::Simple
        && entry.fields.as_ref().is_some_and(|fields| {
            fields.len() == 1 && fields[0].key == "content" && fields[0].heading.is_none()
        })
}

fn role_for(entry: &DocumentType, id: &str) -> Option<Role> {
    match &entry.model {
        RecordModel::Simple => is_identifier(id, &entry.prefix).then_some(Role::Simple),
        RecordModel::Grouped if id.contains('.') => {
            is_member_identifier(id, &entry.prefix).then_some(Role::Member)
        }
        RecordModel::Grouped => is_identifier(id, &entry.prefix).then_some(Role::Group),
        RecordModel::Formatted | RecordModel::Other(_) => None,
    }
}

fn is_member_identifier(id: &str, prefix: &str) -> bool {
    id.split_once('.').is_some_and(|(group, member)| {
        is_identifier(group, prefix)
            && !member.is_empty()
            && member.chars().all(|character| character.is_ascii_digit())
    })
}

/// Returns the configured directory of one document type.
pub(super) fn directory(project_root: &Path, config: &Config, entry: &DocumentType) -> PathBuf {
    project_root
        .join(&config.doc_directory)
        .join(&entry.directory)
}

pub(super) fn read_document(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
    id: &str,
    extension: &str,
) -> Result<String, RecordError> {
    let base = directory(project_root, config, entry);
    let path = locate_record(&base, id, extension, "document")?;
    fs::read_to_string(&path)
        .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))
}

/// Resolves a configured document type by slug.
pub(super) fn document_entry<'a>(
    config: &'a Config,
    slug: &str,
    id: &str,
) -> Result<&'a DocumentType, RecordError> {
    config.document_types.get(slug).ok_or_else(|| not_found(id))
}

pub(super) fn not_found(id: &str) -> RecordError {
    RecordError::NotFound {
        kind: "document",
        id: id.to_owned(),
    }
}
