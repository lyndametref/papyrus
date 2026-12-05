//! Parsing a release's YAML front matter into its record fields.

use serde::Deserialize;

use super::Release;
use crate::backlog::record::{RecordError, description, parse_front_matter};

#[derive(Deserialize)]
struct FrontMatter {
    id: String,
    title: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    references: Vec<String>,
    #[serde(default)]
    created_date: Option<String>,
    #[serde(default)]
    updated_date: Option<String>,
}

pub(super) fn parse(text: &str) -> Result<Release, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Release {
        id: front.id,
        title: front.title,
        status: front.status,
        description: description(body),
        labels: front.labels,
        references: front.references,
        created_date: front.created_date,
        updated_date: front.updated_date,
    })
}
