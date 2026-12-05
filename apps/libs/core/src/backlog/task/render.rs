//! Plain-text and JSON rendering of one task view.

use super::{Task, TaskError};

/// The part of a task that a view prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// Every documented task field.
    Full,
    /// Only the identifier, title, and numbered acceptance criteria.
    AcceptanceCriteria,
}

/// How a rendered view is encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable console text.
    PlainText,
    /// Machine-readable JSON values.
    Json,
}

pub(super) fn render(
    task: &Task,
    mode: ViewMode,
    format: OutputFormat,
) -> Result<String, TaskError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(task, mode)),
        OutputFormat::Json => json(task, mode),
    }
}

fn plain_text(task: &Task, mode: ViewMode) -> String {
    let mut lines = vec![format!("{}: {}", task.id, task.title)];
    if mode == ViewMode::Full {
        lines.push(format!(
            "Status: {}",
            task.status.as_deref().unwrap_or_default()
        ));
        lines.push("Description:".to_owned());
        if let Some(description) = &task.description {
            lines.extend(description.lines().map(str::to_owned));
        }
        lines.push("Acceptance criteria:".to_owned());
    }
    lines.extend(
        task.criteria
            .iter()
            .map(|criterion| format!("{}. {}", criterion.number, criterion.text)),
    );
    if mode == ViewMode::Full {
        lines.push(format!(
            "Milestone: {}",
            task.milestone.as_deref().unwrap_or_default()
        ));
        lines.push(format!("Assignees: {}", task.assignees.join(", ")));
        lines.push(format!("Labels: {}", task.labels.join(", ")));
        lines.push(format!("References: {}", task.references.join(", ")));
        lines.push(format!("Blocked by: {}", task.blocked_by.join(", ")));
        lines.push(format!(
            "Created: {}",
            task.created_date.as_deref().unwrap_or_default()
        ));
        lines.push(format!(
            "Updated: {}",
            task.updated_date.as_deref().unwrap_or_default()
        ));
    }
    lines.join("\n")
}

fn json(task: &Task, mode: ViewMode) -> Result<String, TaskError> {
    let criteria = task
        .criteria
        .iter()
        .map(|criterion| criterion.text.as_str())
        .collect::<Vec<_>>();
    let value = match mode {
        ViewMode::Full => serde_json::json!({
            "id": task.id,
            "title": task.title,
            "status": task.status,
            "description": task.description,
            "acceptance_criteria": criteria,
            "milestone": task.milestone,
            "assignee": task.assignees,
            "labels": task.labels,
            "references": task.references,
            "blocked_by": task.blocked_by,
            "created_date": task.created_date,
            "updated_date": task.updated_date,
        }),
        ViewMode::AcceptanceCriteria => serde_json::json!({
            "id": task.id,
            "title": task.title,
            "acceptance_criteria": criteria,
        }),
    };
    serde_json::to_string(&value).map_err(|error| TaskError::Serialization(error.to_string()))
}
