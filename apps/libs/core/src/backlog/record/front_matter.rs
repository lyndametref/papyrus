//! Splitting and decoding the YAML front matter of a backlog record.

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::RecordError;

/// The front-matter keys shared by task, milestone, and release records.
#[derive(Deserialize)]
pub(crate) struct CommonFrontMatter {
    /// The record identifier.
    pub(crate) id: String,
    /// The record title.
    pub(crate) title: String,
    /// The stored lifecycle status.
    #[serde(default)]
    pub(crate) status: Option<String>,
    /// Free-form classification labels.
    #[serde(default)]
    pub(crate) labels: Vec<String>,
    /// Associations with other managed records.
    #[serde(default)]
    pub(crate) references: Vec<String>,
    /// The creation timestamp as a quoted ISO-8601 UTC string.
    #[serde(default)]
    pub(crate) created_date: Option<String>,
    /// The last update timestamp as a quoted ISO-8601 UTC string.
    #[serde(default)]
    pub(crate) updated_date: Option<String>,
}

/// Parses one record's front matter and returns it with the remaining body.
pub(crate) fn parse<T: DeserializeOwned>(text: &str) -> Result<(T, &str), RecordError> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::record_parse();
    let (yaml, body) = split(text)?;
    let front = serde_yaml::from_str(&quote_at_scalars(yaml))
        .map_err(|error| RecordError::Parse(format!("front matter: {error}")))?;
    Ok((front, body))
}

fn split(text: &str) -> Result<(&str, &str), RecordError> {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Err(RecordError::Parse("record is empty".to_owned()));
    };
    if super::line_without_eol(first) != "---" {
        return Err(RecordError::Parse(
            "record does not start with a front-matter block".to_owned(),
        ));
    }
    let mut offset = first.len();
    let start = offset;
    for line in lines {
        if super::line_without_eol(line) == "---" {
            return Ok((&text[start..offset], &text[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err(RecordError::Parse(
        "front-matter block is not closed".to_owned(),
    ))
}

/// Quotes a list item whose scalar begins with the YAML-reserved `@` indicator.
fn quote_at_scalars(yaml: &str) -> String {
    yaml.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let indent = &line[..line.len() - trimmed.len()];
            match trimmed.strip_prefix("- @") {
                Some(rest) => format!("{indent}- \"@{rest}\""),
                None => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::CommonFrontMatter;

    #[test]
    fn should_parse_every_common_key_and_ignore_an_undeclared_key() {
        let text = "---
id: TASK-009
title: Shared fields
status: ToDo
labels:
  - alpha
references:
  - REQ-001
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-02T11:30:00Z'
owner: platform
---
";
        let (common, _) = super::parse::<CommonFrontMatter>(text).expect("common keys parse");
        assert_eq!(common.id, "TASK-009");
        assert_eq!(common.title, "Shared fields");
        assert_eq!(common.status.as_deref(), Some("ToDo"));
        assert_eq!(common.labels, ["alpha"]);
        assert_eq!(common.references, ["REQ-001"]);
        assert_eq!(common.created_date.as_deref(), Some("2026-12-01T10:00:00Z"));
        assert_eq!(common.updated_date.as_deref(), Some("2026-12-02T11:30:00Z"));
    }

    #[test]
    fn should_default_optional_common_keys_when_they_are_absent() {
        let text = "---\nid: TASK-010\ntitle: Defaults\n---\n";
        let (common, _) = super::parse::<CommonFrontMatter>(text).expect("defaulted keys parse");
        assert_eq!(common.status, None);
        assert!(common.labels.is_empty());
        assert!(common.references.is_empty());
        assert_eq!(common.created_date, None);
        assert_eq!(common.updated_date, None);
    }
}
