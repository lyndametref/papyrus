//! Row construction, grouping, and display ordering for the record-type selector.

use crate::model::{Config, RecordModel};

/// The group a row belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowGroup {
    /// Always-included core record families.
    Backlog,
    /// Decision types from the Seed.
    Decisions,
    /// Document types from the Seed.
    Documents,
}

/// One row in the selector.
#[derive(Debug, Clone)]
pub(crate) struct Row {
    pub(crate) group: RowGroup,
    pub(crate) slug: Option<String>,
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) prefix: String,
    pub(crate) folder: String,
    pub(crate) locked: bool,
}

/// One line in the display order: a group heading or a row index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DisplayLine {
    Heading(RowGroup),
    Row(usize),
}

/// Builds every selector row from the compiled Seed.
pub(crate) fn build_rows(config: &Config) -> Vec<Row> {
    let mut rows = vec![
        backlog_row(
            "Task",
            &config.task_prefix,
            &join_folder(&config.backlog_directory, "tasks"),
        ),
        backlog_row(
            "Milestone",
            &config.milestone_prefix,
            &join_folder(&config.backlog_directory, "milestones"),
        ),
        backlog_row(
            "Release",
            &config.release_prefix,
            &join_folder(&config.backlog_directory, "releases"),
        ),
    ];
    rows.extend(config.decision_types.iter().map(|(slug, entry)| Row {
        group: RowGroup::Decisions,
        slug: Some(slug.clone()),
        name: slug.to_ascii_uppercase(),
        kind: "decision".to_owned(),
        prefix: entry.prefix.clone(),
        folder: join_folder(&config.decision_directory, &entry.directory),
        locked: false,
    }));
    rows.extend(config.document_types.iter().map(|(slug, entry)| Row {
        group: RowGroup::Documents,
        slug: Some(slug.clone()),
        name: entry.record_name.clone().unwrap_or_else(|| slug.clone()),
        kind: model_label(&entry.model),
        prefix: entry.prefix.clone(),
        folder: join_folder(&config.doc_directory, &entry.directory),
        locked: false,
    }));
    rows
}

/// Returns the display label for a group.
pub(crate) fn group_heading(group: RowGroup) -> &'static str {
    match group {
        RowGroup::Backlog => "Backlog",
        RowGroup::Decisions => "Decisions",
        RowGroup::Documents => "Documents",
    }
}

/// Builds the display order by inserting a heading before each new group.
pub(crate) fn display_lines(rows: &[Row]) -> Vec<DisplayLine> {
    let mut lines = Vec::new();
    let mut previous = None;
    for (index, row) in rows.iter().enumerate() {
        if previous != Some(row.group) {
            lines.push(DisplayLine::Heading(row.group));
            previous = Some(row.group);
        }
        lines.push(DisplayLine::Row(index));
    }
    lines
}

/// Returns the display position of a row index.
pub(crate) fn display_index(rows: &[Row], row_index: usize) -> usize {
    display_lines(rows)
        .iter()
        .position(|line| matches!(line, DisplayLine::Row(index) if *index == row_index))
        .unwrap_or(rows.len())
}

/// Returns the number of display lines, including group headings.
pub(crate) fn display_len(rows: &[Row]) -> usize {
    display_lines(rows).len()
}

fn backlog_row(name: &str, prefix: &str, folder: &str) -> Row {
    Row {
        group: RowGroup::Backlog,
        slug: None,
        name: name.to_owned(),
        kind: "backlog".to_owned(),
        prefix: prefix.to_owned(),
        folder: folder.to_owned(),
        locked: true,
    }
}

fn model_label(model: &RecordModel) -> String {
    match model {
        RecordModel::Simple => "simple-record".to_owned(),
        RecordModel::Grouped => "grouped-record".to_owned(),
        RecordModel::Formatted => "formatted-record".to_owned(),
        RecordModel::Other(value) => value.clone(),
    }
}

fn join_folder(root: &str, child: &str) -> String {
    format!("{}/{}/", root.trim_matches('/'), child.trim_matches('/'))
}
