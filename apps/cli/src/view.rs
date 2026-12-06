//! Shared view-mode, output-format, and identifier selection for record commands.

use clap::ArgMatches;
use papyrus_core::backlog::record::{OutputFormat, ViewMode};

use crate::{CliError, InitError};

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

/// Builds the usage error for a token that names no configured command.
pub(super) fn unknown_command(slug: &str) -> CliError {
    InitError::Usage(format!("unknown command {slug}")).into()
}

/// Rejects an identifier that carries a control character such as a newline.
///
/// # Errors
///
/// Returns [`InitError::Validation`] when the identifier contains a control
/// character, so nothing is read or written from the rejected value.
pub(super) fn validate_identifier(id: &str) -> Result<(), CliError> {
    if id.chars().any(char::is_control) {
        return Err(InitError::Validation(vec![format!(
            "{id}: identifier must not contain control characters"
        )])
        .into());
    }
    Ok(())
}
