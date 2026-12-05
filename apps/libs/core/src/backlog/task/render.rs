//! Plain-text and JSON rendering of one task view.

use super::Task;
use crate::backlog::record::{
    OutputFormat, RecordError, ViewMode, criterion_texts, encode_json, push_criteria, push_dates,
    push_description, push_labeled, push_numbered_criteria,
};

pub(super) fn render(
    task: &Task,
    mode: ViewMode,
    format: OutputFormat,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(task, mode)),
        OutputFormat::Json => json(task, mode),
    }
}

fn plain_text(task: &Task, mode: ViewMode) -> String {
    let mut lines = vec![format!("{}: {}", task.id, task.title)];
    if mode == ViewMode::Full {
        push_labeled(
            &mut lines,
            "Status",
            task.status.as_deref().unwrap_or_default(),
        );
        push_description(&mut lines, task.description.as_deref());
        push_criteria(&mut lines, &task.criteria);
        push_labeled(
            &mut lines,
            "Milestone",
            task.milestone.as_deref().unwrap_or_default(),
        );
        push_labeled(&mut lines, "Assignees", &task.assignees.join(", "));
        push_labeled(&mut lines, "Labels", &task.labels.join(", "));
        push_labeled(&mut lines, "References", &task.references.join(", "));
        push_labeled(&mut lines, "Blocked by", &task.blocked_by.join(", "));
        push_dates(
            &mut lines,
            task.created_date.as_deref(),
            task.updated_date.as_deref(),
        );
    } else {
        push_numbered_criteria(&mut lines, &task.criteria);
    }
    lines.join("\n")
}

fn json(task: &Task, mode: ViewMode) -> Result<String, RecordError> {
    let criteria = criterion_texts(&task.criteria);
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
    encode_json(value)
}
