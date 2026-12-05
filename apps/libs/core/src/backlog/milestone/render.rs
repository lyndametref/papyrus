//! Plain-text and JSON rendering of one milestone view.

use super::Milestone;
use crate::backlog::record::{
    OutputFormat, RecordError, ViewMode, criterion_texts, encode_json, push_criteria, push_dates,
    push_description, push_labeled, push_numbered_criteria,
};

pub(super) fn render(
    milestone: &Milestone,
    mode: ViewMode,
    format: OutputFormat,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(milestone, mode)),
        OutputFormat::Json => json(milestone, mode),
    }
}

fn plain_text(milestone: &Milestone, mode: ViewMode) -> String {
    let mut lines = vec![format!("{}: {}", milestone.id, milestone.title)];
    if mode == ViewMode::Full {
        push_labeled(
            &mut lines,
            "Status",
            milestone.status.as_deref().unwrap_or_default(),
        );
        push_description(&mut lines, milestone.description.as_deref());
        push_criteria(&mut lines, &milestone.criteria);
        push_labeled(
            &mut lines,
            "Release",
            milestone.release.as_deref().unwrap_or_default(),
        );
        push_labeled(&mut lines, "Implement", &milestone.implement.join(", "));
        push_labeled(&mut lines, "Labels", &milestone.labels.join(", "));
        push_labeled(&mut lines, "References", &milestone.references.join(", "));
        push_dates(
            &mut lines,
            milestone.created_date.as_deref(),
            milestone.updated_date.as_deref(),
        );
    } else {
        push_numbered_criteria(&mut lines, &milestone.criteria);
    }
    lines.join("\n")
}

fn json(milestone: &Milestone, mode: ViewMode) -> Result<String, RecordError> {
    let criteria = criterion_texts(&milestone.criteria);
    let value = match mode {
        ViewMode::Full => serde_json::json!({
            "id": milestone.id,
            "title": milestone.title,
            "status": milestone.status,
            "description": milestone.description,
            "acceptance_criteria": criteria,
            "release": milestone.release,
            "implement": milestone.implement,
            "labels": milestone.labels,
            "references": milestone.references,
            "created_date": milestone.created_date,
            "updated_date": milestone.updated_date,
        }),
        ViewMode::AcceptanceCriteria => serde_json::json!({
            "id": milestone.id,
            "title": milestone.title,
            "acceptance_criteria": criteria,
        }),
    };
    encode_json(value)
}
