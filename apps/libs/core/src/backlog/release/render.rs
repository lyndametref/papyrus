//! Plain-text and JSON rendering of one release view.

use super::Release;
use crate::backlog::record::{
    OutputFormat, RecordError, encode_json, push_dates, push_description, push_labeled,
};

pub(super) fn render(release: &Release, format: OutputFormat) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(release)),
        OutputFormat::Json => json(release),
    }
}

fn plain_text(release: &Release) -> String {
    let mut lines = vec![format!("{}: {}", release.id, release.title)];
    push_labeled(
        &mut lines,
        "Status",
        release.status.as_deref().unwrap_or_default(),
    );
    push_description(&mut lines, release.description.as_deref());
    push_labeled(&mut lines, "Labels", &release.labels.join(", "));
    push_labeled(&mut lines, "References", &release.references.join(", "));
    push_dates(
        &mut lines,
        release.created_date.as_deref(),
        release.updated_date.as_deref(),
    );
    lines.join("\n")
}

fn json(release: &Release) -> Result<String, RecordError> {
    encode_json(serde_json::json!({
        "id": release.id,
        "title": release.title,
        "status": release.status,
        "description": release.description,
        "labels": release.labels,
        "references": release.references,
        "created_date": release.created_date,
        "updated_date": release.updated_date,
    }))
}
