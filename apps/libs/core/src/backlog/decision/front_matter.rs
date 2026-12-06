//! Parsing a decision's front matter and Nygard body sections.

use serde::Deserialize;

use super::Decision;
use crate::backlog::record::{RecordError, parse_front_matter, section};

#[derive(Deserialize)]
struct FrontMatter {
    id: String,
    title: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    superseded_by: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    references: Vec<String>,
    #[serde(default)]
    created_date: Option<String>,
    #[serde(default)]
    updated_date: Option<String>,
}

pub(super) fn parse(text: &str, decision_type: &str) -> Result<Decision, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Decision {
        id: front.id,
        title: front.title,
        decision_type: decision_type.to_owned(),
        status: front.status,
        decision: section(body, "Decision"),
        context: section(body, "Context"),
        consequences: section(body, "Consequences"),
        superseded_by: front.superseded_by,
        labels: front.labels,
        references: front.references,
        created_date: front.created_date,
        updated_date: front.updated_date,
    })
}
