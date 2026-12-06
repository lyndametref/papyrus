//! Listing the active records of one configured document type.

use std::fs;
use std::path::Path;

use crate::backlog::record::{ListRow, OutputFormat, RecordError, record_paths, render_list};
use crate::model::{Config, DocumentType, RecordModel};

use super::record::document_entry;
use super::types::DocumentRow;

impl DocumentRow {
    /// Loads the active rows of the configured document type `slug`.
    ///
    /// Archived records live under the type's `archive/` subfolder and are not
    /// read, so they never appear in the list.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the slug is not configured,
    /// [`RecordError::Io`] when a record directory or file cannot be read, and
    /// [`RecordError::Parse`] when a record is invalid.
    pub fn list(
        project_root: &Path,
        config: &Config,
        slug: &str,
    ) -> Result<Vec<Self>, RecordError> {
        let entry = document_entry(config, slug, slug)?;
        match &entry.model {
            RecordModel::Simple => Ok(ordered(markdown_rows(project_root, config, entry)?)),
            RecordModel::Grouped => grouped_rows(project_root, config, entry),
            RecordModel::Formatted => Ok(ordered(formatted_rows(project_root, config, entry)?)),
            RecordModel::Other(_) => Err(super::record::not_found(slug)),
        }
    }

    /// Renders list rows as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render_list(rows: &[Self], format: OutputFormat) -> Result<String, RecordError> {
        let list_rows = rows
            .iter()
            .map(|row| ListRow {
                id: &row.id,
                title: &row.title,
                labels: row.labels.as_deref(),
            })
            .collect::<Vec<_>>();
        render_list(&list_rows, format)
    }
}

/// Reads the identifier, title, and labels of every active Markdown record.
fn markdown_rows(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
) -> Result<Vec<DocumentRow>, RecordError> {
    active_rows(project_root, config, entry, "md", markdown_row)
}

fn markdown_row(text: &str, _path: &Path) -> Result<DocumentRow, RecordError> {
    let (general, _, _) = super::front_matter::parse(text)?;
    Ok(DocumentRow {
        id: general.id,
        title: general.title,
        labels: Some(general.labels),
    })
}

/// Reads and parses every active file of one extension in a type directory.
fn active_rows(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
    extension: &str,
    parse: impl Fn(&str, &Path) -> Result<DocumentRow, RecordError>,
) -> Result<Vec<DocumentRow>, RecordError> {
    let base = super::record::directory(project_root, config, entry);
    let mut rows = Vec::new();
    for path in record_paths(&base, extension)? {
        let text = read_text(&path)?;
        rows.push(parse(&text, &path)?);
    }
    Ok(rows)
}

/// Reads one record file as UTF-8 text.
fn read_text(path: &Path) -> Result<String, RecordError> {
    fs::read_to_string(path)
        .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))
}

/// Orders rows by identifier.
fn ordered(mut rows: Vec<DocumentRow>) -> Vec<DocumentRow> {
    rows.sort_by(|left, right| left.id.cmp(&right.id));
    rows
}

/// Merges active group rows and their own member rows: group order first, then
/// member order within each group.
fn grouped_rows(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
) -> Result<Vec<DocumentRow>, RecordError> {
    let mut groups = Vec::new();
    let mut members = Vec::new();
    for row in markdown_rows(project_root, config, entry)? {
        if row.id.contains('.') {
            members.push(row);
        } else {
            groups.push(row);
        }
    }
    groups.sort_by(|left, right| left.id.cmp(&right.id));
    members.sort_by(|left, right| super::members::compare_member_ids(&left.id, &right.id));
    let mut merged = Vec::new();
    for group in groups {
        let prefix = format!("{}.", group.id);
        let owned: Vec<DocumentRow> = members
            .iter()
            .filter(|member| member.id.starts_with(&prefix))
            .cloned()
            .collect();
        merged.push(group);
        merged.extend(owned);
    }
    Ok(merged)
}

/// Reads the title of every active formatted HTML record; formatted records
/// carry no labels.
fn formatted_rows(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
) -> Result<Vec<DocumentRow>, RecordError> {
    active_rows(project_root, config, entry, "html", formatted_row)
}

fn formatted_row(text: &str, path: &Path) -> Result<DocumentRow, RecordError> {
    let id = path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(|| RecordError::Parse(format!("{}: invalid file name", path.display())))?;
    let record = super::formatted::parse(id, text)?;
    Ok(DocumentRow {
        id: record.id,
        title: record.title,
        labels: None,
    })
}

#[cfg(test)]
mod tests {
    use crate::backlog::record::OutputFormat;
    use crate::test_support::TestDir;

    use super::DocumentRow;

    const CONFIG: &str = "\
doc_directory: docs/
document_types:
  widget:
    prefix: WGT
    directory: widgets/
";

    fn document(id: &str, title: &str) -> String {
        format!("---\nid: {id}\ntitle: {title}\nstatus: active\n---\n")
    }

    #[test]
    fn should_render_a_formatted_row_with_identifier_and_title_only() {
        let rows = [DocumentRow {
            id: "MCK-001".to_owned(),
            title: "Checkout flow".to_owned(),
            labels: None,
        }];
        let text = DocumentRow::render_list(&rows, OutputFormat::PlainText)
            .expect("the row renders as text");
        assert_eq!(text, "MCK-001: Checkout flow");
        let json =
            DocumentRow::render_list(&rows, OutputFormat::Json).expect("the row renders as json");
        let value: serde_json::Value = serde_json::from_str(&json).expect("json parses");
        assert_eq!(
            value,
            serde_json::json!([{ "id": "MCK-001", "title": "Checkout flow" }])
        );
    }

    #[test]
    fn should_exclude_archived_records_from_the_list() {
        let directory = TestDir::new();
        let config: crate::model::Config =
            serde_yaml::from_str(CONFIG).expect("the test configuration parses");
        let active = directory.path().join("docs/widgets/WGT-001.md");
        let archived = directory.path().join("docs/widgets/archive/WGT-002.md");
        std::fs::create_dir_all(active.parent().expect("active folder has a parent"))
            .expect("the active folder is created");
        std::fs::create_dir_all(archived.parent().expect("archive folder has a parent"))
            .expect("the archive folder is created");
        std::fs::write(&active, document("WGT-001", "Active"))
            .expect("the active record is written");
        std::fs::write(&archived, document("WGT-002", "Archived"))
            .expect("the archived record is written");
        let rows = DocumentRow::list(directory.path(), &config, "widget").expect("the list loads");
        let ids = rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids, ["WGT-001"]);
    }
}
