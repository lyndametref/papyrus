//! Loading one `formatted-record` HTML document and its fixed metadata.

use std::path::Path;

use serde_yaml::Value;

use crate::backlog::record::{OutputFormat, RecordError, is_identifier};
use crate::model::{Config, RecordModel};

use super::record::{document_entry, not_found, read_document};
use super::types::FormattedRecord;

impl FormattedRecord {
    /// Loads one formatted record from its configured directory, falling back
    /// to that directory's `archive/` subfolder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the type is not configured with
    /// the `formatted-record` model, the identifier does not match the type's
    /// shape, or the file does not exist. Returns [`RecordError::Io`] when the
    /// file cannot be read and [`RecordError::Parse`] when the HTML title or
    /// metadata comment is missing.
    pub fn load(
        project_root: &Path,
        config: &Config,
        slug: &str,
        id: &str,
    ) -> Result<Self, RecordError> {
        let entry = document_entry(config, slug, id)?;
        if entry.model != RecordModel::Formatted || !is_identifier(id, &entry.prefix) {
            return Err(not_found(id));
        }
        let text = read_document(project_root, config, entry, id, "html")?;
        parse(id, &text)
    }

    /// Renders the fixed metadata block as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, format: OutputFormat) -> Result<String, RecordError> {
        super::render::render_formatted(self, format)
    }
}

/// Reads the HTML title and the metadata comment of a formatted record.
pub(super) fn parse(id: &str, text: &str) -> Result<FormattedRecord, RecordError> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::record_parse();
    let title = title(text).ok_or_else(|| parse_error("missing HTML <title> element"))?;
    let (status, references) = metadata(text)?;
    Ok(FormattedRecord {
        id: id.to_owned(),
        title,
        status,
        references,
        document: text.to_owned(),
    })
}

/// Returns the trimmed content of the first HTML `<title>` element.
fn title(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let open = lower.find("<title")?;
    let start = text[open..].find('>')? + open + 1;
    let end = lower[start..].find("</title>")? + start;
    Some(text[start..end].trim().to_owned())
}

/// Returns the status and references from the first comment that holds a
/// `status` metadata key.
fn metadata(text: &str) -> Result<(String, Vec<String>), RecordError> {
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        let after = &rest[start + 4..];
        let Some(end) = after.find("-->") else {
            break;
        };
        rest = &after[end + 3..];
        let Ok(mut mapping) = serde_yaml::from_str::<serde_yaml::Mapping>(&after[..end]) else {
            continue;
        };
        if !mapping.contains_key(Value::String("status".to_owned())) {
            continue;
        }
        let status = super::front_matter::take_string(&mut mapping, "status")
            .ok_or_else(|| parse_error("metadata comment: missing status"))?;
        let references = super::front_matter::take_list(&mut mapping, "references");
        return Ok((status, references));
    }
    Err(parse_error("missing HTML metadata comment"))
}

fn parse_error(message: &str) -> RecordError {
    RecordError::Parse(format!("formatted record: {message}"))
}

#[cfg(test)]
mod tests {
    use super::parse;

    const HTML: &str = "\
<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<title>Checkout flow</title>
<!--
status: approved
references:
  - TASK-001
  - TECH-032
-->
</head>
<body><main>Artifact</main></body>
</html>
";

    #[test]
    fn should_read_the_title_and_metadata_from_an_html_comment() {
        let record = parse("MCK-001", HTML).expect("the document parses");
        assert_eq!(record.id, "MCK-001");
        assert_eq!(record.title, "Checkout flow");
        assert_eq!(record.status, "approved");
        assert_eq!(record.references, ["TASK-001", "TECH-032"]);
    }

    #[test]
    fn should_reject_a_document_without_a_title_element() {
        let error = parse("MCK-001", "<html><head></head><body></body></html>")
            .expect_err("a missing title is rejected");
        assert!(error.to_string().contains("title"), "{error}");
    }

    #[test]
    fn should_reject_a_document_without_a_metadata_comment() {
        let error = parse(
            "MCK-001",
            "<html><head><title>Untitled</title></head><body></body></html>",
        )
        .expect_err("a missing metadata comment is rejected");
        assert!(error.to_string().contains("metadata"), "{error}");
    }
}
