//! Loading, filtering, sorting, and rendering the task list.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use super::Task;
use crate::backlog::milestone;
use crate::backlog::record::{OutputFormat, RecordError, encode_json, read_folder};
use crate::model::Config;

/// A field that filters task list rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FilterField {
    /// The task status.
    Status,
    /// The assigned milestone identifier.
    Milestone,
    /// The release of the assigned milestone.
    Release,
    /// A task label.
    Label,
    /// A task assignee.
    Assignee,
    /// Text contained in the task title.
    Text,
}

impl FilterField {
    /// Returns the command-line name of this filter.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Milestone => "milestone",
            Self::Release => "release",
            Self::Label => "label",
            Self::Assignee => "assignee",
            Self::Text => "text",
        }
    }
}

/// One task list filter and its command-line metadata.
#[derive(Debug, Clone, Copy)]
pub struct FilterSpec {
    /// The filter field.
    pub field: FilterField,
    /// The placeholder shown for the filter value.
    pub value_name: &'static str,
    /// The help text for the filter.
    pub help: &'static str,
    /// Whether the filter takes a `--`-prefixed option instead of a positional value.
    pub long: bool,
}

/// The task list filters, in command-line declaration order.
pub const FILTERS: [FilterSpec; 6] = [
    FilterSpec {
        field: FilterField::Status,
        value_name: "STATUS",
        help: "Filter by task status",
        long: true,
    },
    FilterSpec {
        field: FilterField::Milestone,
        value_name: "ID",
        help: "Filter by milestone identifier",
        long: true,
    },
    FilterSpec {
        field: FilterField::Release,
        value_name: "ID",
        help: "Filter by tasks whose milestone belongs to the release",
        long: true,
    },
    FilterSpec {
        field: FilterField::Label,
        value_name: "LABEL",
        help: "Filter by label",
        long: true,
    },
    FilterSpec {
        field: FilterField::Assignee,
        value_name: "ASSIGNEE",
        help: "Filter by assignee",
        long: true,
    },
    FilterSpec {
        field: FilterField::Text,
        value_name: "TEXT",
        help: "Filter by title text, ignoring case",
        long: false,
    },
];

/// A field that orders task list rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    /// The task identifier.
    Id,
    /// The task title.
    Title,
    /// The task status.
    Status,
    /// The assigned milestone identifier.
    Milestone,
}

impl SortField {
    /// Every sort field, in the order accepted on the command line.
    pub const ALL: [Self; 4] = [Self::Id, Self::Title, Self::Status, Self::Milestone];

    /// Returns the command-line name of this sort field.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Title => "title",
            Self::Status => "status",
            Self::Milestone => "milestone",
        }
    }

    /// Returns the accepted sort field names separated by `, `.
    #[must_use]
    pub fn names() -> String {
        Self::ALL
            .iter()
            .map(|field| field.name())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Parses a `--sort` field name, returning `None` for an unknown field.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.name() == value)
    }
}

/// The filters, ordering, and row cap for one task list.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TaskListOptions {
    filters: BTreeMap<FilterField, String>,
    sort: Option<SortField>,
    limit: Option<usize>,
    ready: bool,
}

impl TaskListOptions {
    /// Adds one filter value to this task list.
    #[must_use]
    pub fn with_filter(mut self, field: FilterField, value: impl Into<String>) -> Self {
        self.filters.insert(field, value.into());
        self
    }

    /// Orders the rows by `sort`.
    #[must_use]
    pub fn with_sort(mut self, sort: SortField) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Keeps at most `limit` rows.
    #[must_use]
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Restricts the rows to unfinished tasks whose dependencies are complete.
    #[must_use]
    pub fn with_ready(mut self) -> Self {
        self.ready = true;
        self
    }

    fn filter(&self, field: FilterField) -> Option<&str> {
        self.filters.get(&field).map(String::as_str)
    }
}

pub(super) fn load(
    project_root: &Path,
    config: &Config,
    options: &TaskListOptions,
) -> Result<Vec<Task>, RecordError> {
    let mut tasks = read_folder(project_root, config, "tasks", Task::parse)?;
    let release_milestones = release_milestones(project_root, config, options)?;
    let readiness = readiness_index(project_root, config, &tasks, options.ready)?;
    retain_tasks(
        &mut tasks,
        options,
        release_milestones.as_deref(),
        readiness.as_ref(),
    );
    sort_and_limit(&mut tasks, options);
    Ok(tasks)
}

/// Resolves the release filter to the identifiers of its milestones.
fn release_milestones(
    project_root: &Path,
    config: &Config,
    options: &TaskListOptions,
) -> Result<Option<Vec<String>>, RecordError> {
    options
        .filter(FilterField::Release)
        .map(|release| milestone::ids_for_release(project_root, config, release))
        .transpose()
}

/// The status and dependency edges for every known task, keyed by identifier.
type TaskNodes = HashMap<String, TaskNode>;

/// One task's status and the identifiers it is blocked by.
struct TaskNode {
    status: Option<String>,
    blocked_by: Vec<String>,
}

impl TaskNode {
    fn from_task(task: &Task) -> Self {
        Self {
            status: task.status.clone(),
            blocked_by: task.blocked_by.clone(),
        }
    }
}

/// Everything needed to derive readiness for one task list.
struct ReadinessIndex {
    final_status: Option<String>,
    nodes: TaskNodes,
    cycles: HashSet<String>,
}

/// Builds the readiness index, or `None` when the ready flag is unset.
fn readiness_index(
    project_root: &Path,
    config: &Config,
    active: &[Task],
    ready: bool,
) -> Result<Option<ReadinessIndex>, RecordError> {
    if !ready {
        return Ok(None);
    }
    let nodes = task_nodes(project_root, config, active)?;
    let cycles = cycle_ids(&nodes);
    Ok(Some(ReadinessIndex {
        final_status: config.statuses.last().map(|pair| pair.name.clone()),
        nodes,
        cycles,
    }))
}

/// Collects active tasks and archived tasks by identifier, preferring active rows.
fn task_nodes(
    project_root: &Path,
    config: &Config,
    active: &[Task],
) -> Result<TaskNodes, RecordError> {
    let mut nodes: TaskNodes = active
        .iter()
        .map(|task| (task.id.clone(), TaskNode::from_task(task)))
        .collect();
    for task in read_folder(project_root, config, "tasks/archive", Task::parse)? {
        nodes
            .entry(task.id.clone())
            .or_insert_with(|| TaskNode::from_task(&task));
    }
    Ok(nodes)
}

/// Returns the identifiers that are part of at least one `blocked_by` cycle.
fn cycle_ids(nodes: &TaskNodes) -> HashSet<String> {
    nodes
        .keys()
        .filter(|id| is_in_cycle(nodes, id.as_str()))
        .cloned()
        .collect()
}

/// Returns whether `start` is reachable from itself through `blocked_by` edges.
fn is_in_cycle(nodes: &TaskNodes, start: &str) -> bool {
    let Some(node) = nodes.get(start) else {
        return false;
    };
    let mut pending: Vec<&str> = node.blocked_by.iter().map(String::as_str).collect();
    let mut visited = HashSet::new();
    while let Some(current) = pending.pop() {
        if current == start {
            return true;
        }
        if !visited.insert(current) {
            continue;
        }
        if let Some(next) = nodes.get(current) {
            pending.extend(next.blocked_by.iter().map(String::as_str));
        }
    }
    false
}

/// Drops tasks that do not match the filters or, when set, the readiness rule.
fn retain_tasks(
    tasks: &mut Vec<Task>,
    options: &TaskListOptions,
    release_milestones: Option<&[String]>,
    readiness: Option<&ReadinessIndex>,
) {
    tasks.retain(|task| {
        matches_filter_fields(task, options, release_milestones)
            && readiness.is_none_or(|index| is_ready(task, index))
    });
}

/// Orders the tasks by identifier and the requested field, then caps the rows.
fn sort_and_limit(tasks: &mut Vec<Task>, options: &TaskListOptions) {
    tasks.sort_by(|left, right| left.id.cmp(&right.id));
    if let Some(field) = options.sort {
        tasks.sort_by(|left, right| compare(field, left, right));
    }
    if let Some(limit) = options.limit {
        tasks.truncate(limit);
    }
}

/// Returns whether `task` is unfinished and every dependency is complete.
fn is_ready(task: &Task, index: &ReadinessIndex) -> bool {
    let Some(final_status) = index.final_status.as_deref() else {
        return false;
    };
    if task.status.as_deref() == Some(final_status) || index.cycles.contains(&task.id) {
        return false;
    }
    task.blocked_by.iter().all(|id| {
        !index.cycles.contains(id)
            && index
                .nodes
                .get(id)
                .is_some_and(|node| node.status.as_deref() == Some(final_status))
    })
}

fn matches_filter_fields(
    task: &Task,
    options: &TaskListOptions,
    release_milestones: Option<&[String]>,
) -> bool {
    FILTERS.iter().all(|spec| {
        matches_filter_field(
            task,
            spec.field,
            options.filter(spec.field),
            release_milestones,
        )
    })
}

fn matches_filter_field(
    task: &Task,
    field: FilterField,
    value: Option<&str>,
    release_milestones: Option<&[String]>,
) -> bool {
    let Some(value) = value else {
        return true;
    };
    match field {
        FilterField::Status => task.status.as_deref() == Some(value),
        FilterField::Milestone => task.milestone.as_deref() == Some(value),
        FilterField::Release => matches_release(task, release_milestones),
        FilterField::Label => task.labels.iter().any(|label| label == value),
        FilterField::Assignee => task.assignees.iter().any(|assignee| assignee == value),
        FilterField::Text => task.title.to_lowercase().contains(&value.to_lowercase()),
    }
}

fn matches_release(task: &Task, release_milestones: Option<&[String]>) -> bool {
    release_milestones.is_some_and(|identifiers| {
        task.milestone
            .as_ref()
            .is_some_and(|milestone| identifiers.contains(milestone))
    })
}

fn compare(field: SortField, left: &Task, right: &Task) -> Ordering {
    match field {
        SortField::Id => left.id.cmp(&right.id),
        SortField::Title => left.title.to_lowercase().cmp(&right.title.to_lowercase()),
        SortField::Status => {
            sort_key(left.status.as_deref()).cmp(sort_key(right.status.as_deref()))
        }
        SortField::Milestone => {
            sort_key(left.milestone.as_deref()).cmp(sort_key(right.milestone.as_deref()))
        }
    }
}

fn sort_key(value: Option<&str>) -> &str {
    value.unwrap_or("")
}

pub(super) fn render(tasks: &[Task], format: OutputFormat) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(tasks.iter().map(plain_text).collect::<Vec<_>>().join("\n")),
        OutputFormat::Json => encode_json(serde_json::Value::Array(
            tasks.iter().map(json_row).collect(),
        )),
    }
}

fn plain_text(task: &Task) -> String {
    let line = format!("{}: {}", task.id, task.title);
    if task.labels.is_empty() {
        line
    } else {
        format!("{line} [{}]", task.labels.join(", "))
    }
}

fn json_row(task: &Task) -> serde_json::Value {
    serde_json::json!({
        "id": task.id,
        "title": task.title,
        "labels": task.labels,
    })
}
