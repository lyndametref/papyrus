//! Plain-text and JSON rendering of one decision view.

use super::Decision;
use crate::backlog::record::{
    OutputFormat, RecordError, encode_json, push_dates, push_labeled, push_section,
};

pub(super) fn render(decision: &Decision, format: OutputFormat) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(decision)),
        OutputFormat::Json => json(decision),
    }
}

fn plain_text(decision: &Decision) -> String {
    let mut lines = vec![format!("{}: {}", decision.id, decision.title)];
    push_labeled(&mut lines, "Type", &decision.decision_type);
    push_labeled(
        &mut lines,
        "Status",
        decision.status.as_deref().unwrap_or_default(),
    );
    if let Some(successor) = &decision.superseded_by {
        push_labeled(&mut lines, "Superseded by", successor);
    }
    push_section(&mut lines, "Decision", decision.decision.as_deref());
    push_section(&mut lines, "Context", decision.context.as_deref());
    push_section(&mut lines, "Consequences", decision.consequences.as_deref());
    push_labeled(&mut lines, "Labels", &decision.labels.join(", "));
    push_labeled(&mut lines, "References", &decision.references.join(", "));
    push_dates(
        &mut lines,
        decision.created_date.as_deref(),
        decision.updated_date.as_deref(),
    );
    lines.join("\n")
}

fn json(decision: &Decision) -> Result<String, RecordError> {
    encode_json(serde_json::json!({
        "id": decision.id,
        "title": decision.title,
        "type": decision.decision_type,
        "status": decision.status,
        "decision": decision.decision,
        "context": decision.context,
        "consequences": decision.consequences,
        "superseded_by": decision.superseded_by,
        "labels": decision.labels,
        "references": decision.references,
        "created_date": decision.created_date,
        "updated_date": decision.updated_date,
    }))
}

pub(super) fn render_list(
    decisions: &[Decision],
    format: OutputFormat,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(decisions
            .iter()
            .map(plain_text_row)
            .collect::<Vec<_>>()
            .join("\n")),
        OutputFormat::Json => encode_json(serde_json::Value::Array(
            decisions.iter().map(json_row).collect(),
        )),
    }
}

fn plain_text_row(decision: &Decision) -> String {
    let mut line = format!("{}: {}", decision.id, decision.title);
    if !decision.labels.is_empty() {
        line.push_str(&format!(" [{}]", decision.labels.join(", ")));
    }
    line.push_str(&format!(
        " | Type: {} | Status: {} | Created: {} | Updated: {}",
        decision.decision_type,
        decision.status.as_deref().unwrap_or_default(),
        decision.created_date.as_deref().unwrap_or_default(),
        decision.updated_date.as_deref().unwrap_or_default(),
    ));
    line
}

fn json_row(decision: &Decision) -> serde_json::Value {
    serde_json::json!({
        "id": decision.id,
        "title": decision.title,
        "labels": decision.labels,
        "type": decision.decision_type,
        "status": decision.status,
        "created_date": decision.created_date,
        "updated_date": decision.updated_date,
    })
}
