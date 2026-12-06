//! Dispatch for the configured document-type commands.

use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::Path;

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::backlog::record::OutputFormat;
use papyrus_core::document::{DocumentRecord, DocumentRow, FormattedRecord};
use papyrus_core::model::{Config, DocumentType, RecordModel};

use crate::{CliError, InitError, color_enabled, config};

/// The subcommand parsed for a configured document type.
enum DocumentCommand {
    /// List the active records of the type.
    List,
    /// View one record of the type.
    View { id: String },
}

/// One parsed document-type request.
struct DocumentRequest {
    command: DocumentCommand,
    format: OutputFormat,
    style: bool,
}

/// Builds the command tree for one configured document type.
fn command(slug: &str) -> Command {
    Command::new(slug.to_owned())
        .about(format!("Manage {slug} documents."))
        .subcommand(Command::new("list").about("List records"))
        .subcommand(
            Command::new("view").about("View one record").arg(
                Arg::new("id")
                    .value_name("ID")
                    .required(true)
                    .help("Record identifier"),
            ),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Machine-readable JSON output"),
        )
        .arg(
            Arg::new("no-color")
                .long("no-color")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Disable ANSI colour output"),
        )
}

/// Parses and runs one configured document-type command.
pub(super) fn run_document(
    root: &ArgMatches,
    slug: &str,
    sub_matches: &ArgMatches,
    loaded: Option<config::LoadedProject>,
) -> Result<(), CliError> {
    let Some((project_dir, loaded)) = loaded else {
        return Err(unknown_command(slug));
    };
    let config = loaded.effective();
    let Some(entry) = config.document_types.get(slug) else {
        return Err(unknown_command(slug));
    };
    let request = document_request(root, slug, sub_matches)?;
    match request.command {
        DocumentCommand::List => run_list(&project_dir, config, slug, request.format),
        DocumentCommand::View { id } => run_view(
            &project_dir,
            config,
            slug,
            entry,
            &id,
            request.format,
            request.style,
        ),
    }
}

fn run_list(
    project_dir: &Path,
    config: &Config,
    slug: &str,
    format: OutputFormat,
) -> Result<(), CliError> {
    let rows = DocumentRow::list(project_dir, config, slug)?;
    let rendered = DocumentRow::render_list(&rows, format)?;
    if !rendered.is_empty() {
        println!("{rendered}");
    }
    Ok(())
}

fn run_view(
    project_dir: &Path,
    config: &Config,
    slug: &str,
    entry: &DocumentType,
    id: &str,
    format: OutputFormat,
    style: bool,
) -> Result<(), CliError> {
    validate_identifier(id)?;
    let rendered = match &entry.model {
        RecordModel::Formatted => {
            FormattedRecord::load(project_dir, config, slug, id)?.render(format)?
        }
        RecordModel::Simple | RecordModel::Grouped => {
            DocumentRecord::load(project_dir, config, slug, id)?.render(format, style)?
        }
        RecordModel::Other(_) => return Err(unknown_command(slug)),
    };
    println!("{rendered}");
    Ok(())
}

fn unknown_command(slug: &str) -> CliError {
    InitError::Usage(format!("unknown command {slug}")).into()
}

/// Parses the subcommand and the global output options of a document type.
fn document_request(
    root: &ArgMatches,
    slug: &str,
    sub_matches: &ArgMatches,
) -> Result<DocumentRequest, CliError> {
    let arguments: Vec<OsString> = sub_matches
        .get_many::<OsString>("")
        .map(|values| values.cloned().collect())
        .unwrap_or_default();
    let parsed = command(slug)
        .try_get_matches_from(std::iter::once(OsString::from(slug)).chain(arguments))
        .unwrap_or_else(|error| error.exit());
    let format = output_format(root, &parsed);
    let style = style_enabled(
        color_enabled(root),
        parsed.get_flag("no-color"),
        std::io::stdout().is_terminal(),
    );
    let command = match parsed.subcommand() {
        Some(("list", _)) => DocumentCommand::List,
        Some(("view", view_matches)) => DocumentCommand::View {
            id: view_matches
                .get_one::<String>("id")
                .ok_or_else(|| InitError::Usage(format!("{slug} view requires an identifier")))?
                .clone(),
        },
        _ => return Err(InitError::Usage(format!("{slug} requires a command")).into()),
    };
    Ok(DocumentRequest {
        command,
        format,
        style,
    })
}

/// Selects the output format from the global and local `--json` flags.
fn output_format(root: &ArgMatches, parsed: &ArgMatches) -> OutputFormat {
    if root.get_flag("json") || parsed.get_flag("json") {
        OutputFormat::Json
    } else {
        OutputFormat::PlainText
    }
}

/// Returns whether ANSI styling is applied for this run.
fn style_enabled(color: bool, no_color: bool, terminal: bool) -> bool {
    color && !no_color && terminal
}

/// Rejects an identifier that carries a control character such as a newline.
fn validate_identifier(id: &str) -> Result<(), CliError> {
    if id.chars().any(char::is_control) {
        return Err(InitError::Validation(vec![format!(
            "{id}: identifier must not contain control characters"
        )])
        .into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{command, style_enabled};

    #[test]
    fn should_enable_style_on_a_terminal_when_no_color_is_absent() {
        assert!(style_enabled(true, false, true));
    }

    #[test]
    fn should_disable_style_when_no_color_is_requested_on_a_terminal() {
        let parsed = command("widget")
            .try_get_matches_from(["widget", "view", "WGT-001", "--no-color"])
            .expect("test arguments are valid");
        assert!(parsed.get_flag("no-color"));
        assert!(!style_enabled(true, parsed.get_flag("no-color"), true));
    }

    #[test]
    fn should_disable_style_off_a_terminal() {
        assert!(!style_enabled(true, false, false));
    }
}
