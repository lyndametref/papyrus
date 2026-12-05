//! Parsing a task's YAML front matter into its record fields.

use serde::Deserialize;

use super::{Task, TaskError, body};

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

pub(super) fn parse(text: &str) -> Result<Task, TaskError> {
    let (yaml, body) = split_front_matter(text)?;
    let front: FrontMatter = serde_yaml::from_str(&quote_at_scalars(yaml))
        .map_err(|error| TaskError::Parse(format!("front matter: {error}")))?;
    Ok(Task {
        id: front.id,
        title: front.title,
        status: front.status,
        description: body::description(body),
        criteria: body::criteria(body),
        milestone: front.milestone,
        assignees: front.assignee,
        labels: front.labels,
        references: front.references,
        blocked_by: front.blocked_by,
        created_date: front.created_date,
        updated_date: front.updated_date,
    })
}

fn split_front_matter(text: &str) -> Result<(&str, &str), TaskError> {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Err(TaskError::Parse("record is empty".to_owned()));
    };
    if super::line_without_eol(first) != "---" {
        return Err(TaskError::Parse(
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
    Err(TaskError::Parse(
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
