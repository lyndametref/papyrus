//! Listing releases and rendering their rows.

use std::path::Path;

use super::Release;
use crate::backlog::record::{ListRow, OutputFormat, RecordError, read_folder, render_list};
use crate::model::Config;

pub(super) fn load(project_root: &Path, config: &Config) -> Result<Vec<Release>, RecordError> {
    read_folder(project_root, config, "releases", Release::parse)
}

pub(super) fn render(releases: &[Release], format: OutputFormat) -> Result<String, RecordError> {
    let rows = releases
        .iter()
        .map(|release| ListRow {
            id: &release.id,
            title: &release.title,
            labels: Some(&release.labels),
        })
        .collect::<Vec<_>>();
    render_list(&rows, format)
}
