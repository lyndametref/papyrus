//! Shared view-mode and output-format selection for record commands.

use clap::ArgMatches;
use papyrus_core::backlog::record::{OutputFormat, ViewMode};

/// Returns the view mode selected by the `--ac` flag.
pub(super) fn mode(acceptance_criteria: bool) -> ViewMode {
    if acceptance_criteria {
        ViewMode::AcceptanceCriteria
    } else {
        ViewMode::Full
    }
}

/// Returns the output format selected by the global `--json` flag.
pub(super) fn format(root: &ArgMatches) -> OutputFormat {
    if root.get_flag("json") {
        OutputFormat::Json
    } else {
        OutputFormat::PlainText
    }
}
