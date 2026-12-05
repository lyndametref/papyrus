//! Parsing a milestone's YAML front matter into its record fields.

use serde::Deserialize;

use super::Milestone;
use crate::backlog::record::{RecordError, criteria, description, parse_front_matter};

#[derive(Deserialize)]
struct FrontMatter {
    id: String,
    title: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    release: Option<String>,
    #[serde(default)]
    implement: Vec<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    references: Vec<String>,
    #[serde(default)]
    created_date: Option<String>,
    #[serde(default)]
    updated_date: Option<String>,
}

pub(super) fn parse(text: &str) -> Result<Milestone, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Milestone {
        id: front.id,
        title: front.title,
        status: front.status,
        description: description(body),
        release: front.release,
        criteria: criteria(body),
        implement: front.implement,
        labels: front.labels,
        references: front.references,
        created_date: front.created_date,
        updated_date: front.updated_date,
    })
}
