//! Deriving task readiness from stored dependency edges.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::Task;
use crate::backlog::record::{RecordError, read_folder};
use crate::model::Config;

/// The status, milestone, and dependencies for every known task, keyed by identifier.
type TaskNodes = HashMap<String, TaskNode>;

/// One task's status, milestone, and the identifiers it is blocked by.
struct TaskNode {
    status: Option<String>,
    milestone: Option<String>,
    blocked_by: Vec<String>,
}

impl TaskNode {
    fn from_task(task: &Task) -> Self {
        Self {
            status: task.status.clone(),
            milestone: task.milestone.clone(),
            blocked_by: task.blocked_by.clone(),
        }
    }
}

/// The task graph used to derive readiness for tasks and milestones.
pub(crate) struct TaskReadiness {
    final_status: Option<String>,
    nodes: TaskNodes,
    cycles: HashSet<String>,
}

impl TaskReadiness {
    /// Builds the graph from the active tasks and the archived task fallbacks.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Io`] when the task archive cannot be read, and
    /// [`RecordError::Parse`] when an archived task is invalid.
    pub(crate) fn new(
        project_root: &Path,
        config: &Config,
        active: &[Task],
    ) -> Result<Self, RecordError> {
        let nodes = task_nodes(project_root, config, active)?;
        let cycles = cycle_ids(&nodes);
        Ok(Self {
            final_status: config.statuses.last().map(|pair| pair.name.clone()),
            nodes,
            cycles,
        })
    }

    /// Returns whether `task` is unfinished and every dependency is complete.
    pub(crate) fn is_ready(&self, task: &Task) -> bool {
        let Some(final_status) = self.final_status.as_deref() else {
            return false;
        };
        if task.status.as_deref() == Some(final_status) || self.cycles.contains(&task.id) {
            return false;
        }
        task.blocked_by.iter().all(|id| {
            !self.cycles.contains(id)
                && self
                    .nodes
                    .get(id)
                    .is_some_and(|node| node.status.as_deref() == Some(final_status))
        })
    }

    /// Returns whether `task` has reached the final status.
    pub(crate) fn is_final(&self, task: &Task) -> bool {
        self.final_status
            .as_deref()
            .is_some_and(|final_status| task.status.as_deref() == Some(final_status))
    }

    /// Returns whether every non-final task assigned to `milestone` can be worked on.
    ///
    /// A task can be worked on when it is ready, or when every blocker that is
    /// not final belongs to the same milestone.
    pub(crate) fn is_milestone_ready(&self, tasks: &[Task], milestone: &str) -> bool {
        let mut has_unfinished = false;
        for task in tasks
            .iter()
            .filter(|task| task.milestone.as_deref() == Some(milestone))
        {
            if self.is_final(task) {
                continue;
            }
            has_unfinished = true;
            if !self.is_ready_within(task, milestone) {
                return false;
            }
        }
        has_unfinished
    }

    /// Returns whether `task` is ready, or its remaining blockers all belong to `milestone`.
    fn is_ready_within(&self, task: &Task, milestone: &str) -> bool {
        if self.is_ready(task) {
            return true;
        }
        let Some(final_status) = self.final_status.as_deref() else {
            return false;
        };
        if self.cycles.contains(&task.id) {
            return false;
        }
        task.blocked_by.iter().all(|id| {
            if self.cycles.contains(id) {
                return false;
            }
            match self.nodes.get(id) {
                Some(node) => {
                    node.status.as_deref() == Some(final_status)
                        || node.milestone.as_deref() == Some(milestone)
                }
                None => false,
            }
        })
    }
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
