//! Listing milestones and rendering their rows.

use std::path::Path;

use super::Milestone;
use crate::backlog::record::{ListRow, OutputFormat, RecordError, read_folder, render_list};
use crate::backlog::task::Task;
use crate::backlog::task::readiness::TaskReadiness;
use crate::model::Config;

pub(super) fn load(
    project_root: &Path,
    config: &Config,
    ready: bool,
) -> Result<Vec<Milestone>, RecordError> {
    let milestones = read_folder(project_root, config, "milestones", Milestone::parse)?;
    if !ready {
        return Ok(milestones);
    }
    let tasks = read_folder(project_root, config, "tasks", Task::parse)?;
    let readiness = TaskReadiness::new(project_root, config, &tasks)?;
    Ok(milestones
        .into_iter()
        .filter(|milestone| is_ready(milestone, &tasks, &readiness))
        .collect())
}

fn is_ready(milestone: &Milestone, tasks: &[Task], readiness: &TaskReadiness) -> bool {
    milestone.status.as_deref() == Some("open")
        && readiness.is_milestone_ready(tasks, &milestone.id)
}

pub(super) fn render(
    milestones: &[Milestone],
    format: OutputFormat,
) -> Result<String, RecordError> {
    let rows = milestones
        .iter()
        .map(|milestone| ListRow {
            id: &milestone.id,
            title: &milestone.title,
            labels: Some(&milestone.labels),
        })
        .collect::<Vec<_>>();
    render_list(&rows, format)
}
