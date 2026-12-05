//! Parsing a task's YAML front matter into its record fields.

use serde::Deserialize;

use super::Task;
use super::body::{criteria, description};
use crate::backlog::record::{RecordError, parse_front_matter};

#[derive(Deserialize)]
struct FrontMatter {
    id: String,
    title: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    assignee: Vec<String>,
    #[serde(default)]
    milestone: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    references: Vec<String>,
    #[serde(default)]
    blocked_by: Vec<String>,
    #[serde(default)]
    created_date: Option<String>,
    #[serde(default)]
    updated_date: Option<String>,
}

pub(super) fn parse(text: &str) -> Result<Task, RecordError> {
    let (front, body) = parse_front_matter::<FrontMatter>(text)?;
    Ok(Task {
        id: front.id,
        title: front.title,
        status: front.status,
        description: description(body),
        criteria: criteria(body),
        milestone: front.milestone,
        assignees: front.assignee,
        labels: front.labels,
        references: front.references,
        blocked_by: front.blocked_by,
        created_date: front.created_date,
        updated_date: front.updated_date,
    })
}
