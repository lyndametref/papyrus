//! Parsing a milestone's YAML front matter into its record fields.

use serde::Deserialize;

use super::Milestone;
use crate::backlog::record::{
    CommonFrontMatter, RecordError, criteria, description, parse_front_matter,
};

#[derive(Deserialize)]
struct FrontMatter {
    #[serde(flatten)]
    common: CommonFrontMatter,
    #[serde(default)]
    release: Option<String>,
    #[serde(default)]
    implement: Vec<String>,
}

pub(super) fn parse(text: &str) -> Result<Milestone, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Milestone {
        id: front.common.id,
        title: front.common.title,
        status: front.common.status,
        description: description(body),
        release: front.release,
        criteria: criteria(body),
        implement: front.implement,
        labels: front.common.labels,
        references: front.common.references,
        created_date: front.common.created_date,
        updated_date: front.common.updated_date,
    })
}
