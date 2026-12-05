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
    let mut text = header(id, title, status);
    if let Some(milestone) = milestone {
        text.push_str(&format!("milestone: {milestone}\n"));
    }
    text.push_str(&plain_list("labels", labels));
    text.push_str(&quoted_list("assignee", assignees));
    text.push_str(FOOTER);
    text
}

/// Builds one task record with optional milestone, `blocked_by`, and `references`.
// TASK-016: used by the CLI readiness targets only; remove once the fixture is
// split per test target.
#[allow(dead_code)]
pub fn task_with_dependencies(
    id: &str,
    title: &str,
    status: &str,
    milestone: Option<&str>,
    labels: &[&str],
    blocked_by: &[&str],
    references: &[&str],
) -> String {
    let mut text = header(id, title, status);
    if let Some(milestone) = milestone {
        text.push_str(&format!("milestone: {milestone}\n"));
    }
    text.push_str(&plain_list("labels", labels));
    text.push_str(&plain_list("blocked_by", blocked_by));
    text.push_str(&plain_list("references", references));
    text.push_str(FOOTER);
    text
}

const FOOTER: &str = "---\n\n## Description\n\nA task.\n";

fn header(id: &str, title: &str, status: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\nstatus: {status}\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T11:30:00Z'\n"
    )
}

fn plain_list(key: &str, values: &[&str]) -> String {
    list(key, values, "")
}

fn quoted_list(key: &str, values: &[&str]) -> String {
    list(key, values, "\"")
}

fn list(key: &str, values: &[&str], quote: &str) -> String {
    if values.is_empty() {
        return String::new();
    }
    let mut text = format!("{key}:\n");
    for value in values {
        text.push_str(&format!("  - {quote}{value}{quote}\n"));
    }
    text
}
