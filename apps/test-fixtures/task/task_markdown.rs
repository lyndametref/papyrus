//! Builds task Markdown fixtures shared by the core and CLI test suites.

/// Builds one task record with fixed dates and optional milestone, labels, and assignees.
pub fn task(
    id: &str,
    title: &str,
    status: &str,
    milestone: Option<&str>,
    labels: &[&str],
    assignees: &[&str],
) -> String {
    let mut text = format!(
        "---\nid: {id}\ntitle: \"{title}\"\nstatus: {status}\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T11:30:00Z'\n"
    );
    if let Some(milestone) = milestone {
        text.push_str(&format!("milestone: {milestone}\n"));
    }
    if !labels.is_empty() {
        text.push_str("labels:\n");
        for label in labels {
            text.push_str(&format!("  - {label}\n"));
        }
    }
    if !assignees.is_empty() {
        text.push_str("assignee:\n");
        for assignee in assignees {
            text.push_str(&format!("  - \"{assignee}\"\n"));
        }
    }
    text.push_str("---\n\n## Description\n\nA task.\n");
    text
}
