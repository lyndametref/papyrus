//! Parsing a release's YAML front matter into its record fields.

use serde::Deserialize;

use super::Release;
use crate::backlog::record::{CommonFrontMatter, RecordError, description, parse_front_matter};

#[derive(Deserialize)]
struct FrontMatter {
    #[serde(flatten)]
    common: CommonFrontMatter,
}

pub(super) fn parse(text: &str) -> Result<Release, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Release {
        id: front.common.id,
        title: front.common.title,
        status: front.common.status,
        description: description(body),
        labels: front.common.labels,
        references: front.common.references,
        created_date: front.common.created_date,
        updated_date: front.common.updated_date,
    })
}
