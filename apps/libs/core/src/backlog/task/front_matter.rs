//! Parsing a task's YAML front matter into its record fields.

use serde::Deserialize;

use super::Task;
use crate::backlog::record::{
    CommonFrontMatter, RecordError, criteria, description, parse_front_matter,
};

#[derive(Deserialize)]
struct FrontMatter {
    #[serde(flatten)]
    common: CommonFrontMatter,
    #[serde(default)]
    assignee: Vec<String>,
    #[serde(default)]
    milestone: Option<String>,
    #[serde(default)]
    blocked_by: Vec<String>,
}

pub(super) fn parse(text: &str) -> Result<Task, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Task {
        id: front.common.id,
        title: front.common.title,
        status: front.common.status,
        description: description(body),
        criteria: criteria(body),
        milestone: front.milestone,
        assignees: front.assignee,
        labels: front.common.labels,
        references: front.common.references,
        blocked_by: front.blocked_by,
        created_date: front.common.created_date,
        updated_date: front.common.updated_date,
    })
}
