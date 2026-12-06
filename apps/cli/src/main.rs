//! Papyrus command-line interface.

use std::ffi::OsStr;
use std::io::{self, BufRead, BufReader, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::backlog::record::RecordError;
use papyrus_core::config::{ConfigError, LoadedConfig};
use papyrus_core::init::selector::{
    self, ByteKeySource, SelectorState, SizeSource, SttySizeSource, SttyTerminalMode,
    interactive_available,
};
use papyrus_core::sanitize::validate_name;
use papyrus_core::{
    InitError, InitRequest, InitSelection, initialize_selected, initialize_selected_prompted,
};

mod config;
mod decision;
mod document;
mod milestone;
mod release;
mod startup;
mod task;
mod view;

fn main() -> ExitCode {
    let startup = startup::StartupOptions::scan(std::env::args_os());
    let loaded = config::load_for_startup(&startup);
    let matches = match command_with(loaded.as_ref()).try_get_matches() {
        Ok(matches) => matches,
        Err(error) => error.exit(),
    };
    match run(&matches) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report(&error);
            ExitCode::from(error.exit_code())
        }
    }
}

#[cfg(test)]
fn command() -> Command {
    command_with(None)
}

fn command_with(loaded: Option<&LoadedConfig>) -> Command {
    let mut command = global_arguments(Command::new("papyrus"))
        .version(env!("CARGO_PKG_VERSION"))
        .about("Papyrus project and record tooling")
        .allow_external_subcommands(true)
        .subcommand(init_command())
        .subcommand(config::command())
        .subcommand(task::command())
        .subcommand(milestone::command())
        .subcommand(release::command());
    if let Some(loaded) = loaded {
        for slug in loaded.effective().decision_types.keys() {
            command = command.subcommand(decision::command(slug));
        }
    }
    command
}

fn global_arguments(command: Command) -> Command {
    command
        .arg(
            Arg::new("dir")
                .long("dir")
                .value_name("PATH")
                .help("Project directory")
                .global(true),
        )
        .arg(
            Arg::new("config")
                .long("config")
                .value_name("PATH")
                .help("Configuration file")
                .global(true),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help("Machine-readable JSON output")
                .global(true),
        )
        .arg(
            Arg::new("no-color")
                .long("no-color")
                .action(ArgAction::SetTrue)
                .help("Disable ANSI colour output")
                .global(true),
        )
}

fn init_command() -> Command {
    Command::new("init")
        .about("Initialize a Papyrus project")
        .arg(Arg::new("name").value_name("NAME").required(true))
        .arg(
            Arg::new("force")
                .long("force")
                .action(ArgAction::SetTrue)
                .help("Replace an existing configuration"),
        )
}

fn run(matches: &ArgMatches) -> Result<(), CliError> {
    let Some((name, sub_matches)) = matches.subcommand() else {
        return Err(InitError::Usage("a command is required".to_owned()).into());
    };
    let surface = config::command_surface(matches, name, sub_matches);
    config::dispatch(matches, surface, |loaded| match name {
        "init" => run_init(matches, sub_matches).map_err(CliError::from),
        "config" => config::run_config(matches, sub_matches),
        "task" => task::run_task(matches, sub_matches, loaded),
        "milestone" => milestone::run_milestone(matches, sub_matches, loaded),
        "release" => release::run_release(matches, sub_matches, loaded),
        other => {
            let configured = loaded
                .as_ref()
                .is_some_and(|(_, loaded)| loaded.effective().decision_types.contains_key(other));
            if configured {
                decision::run_decision(matches, other, sub_matches, loaded)
            } else {
                document::run_document(matches, other, sub_matches, loaded)
            }
        }
    })
}

/// Runs `init` from `--dir`.
///
/// The global `--config` and `--json` options are accepted by the command line
/// but not consumed here; `init` writes the project configuration itself.
fn run_init(root: &ArgMatches, init: &ArgMatches) -> Result<(), InitError> {
    let name = init
        .get_one::<String>("name")
        .ok_or_else(|| InitError::Usage("init requires NAME".to_owned()))?;
    let dir = root
        .get_one::<String>("dir")
        .or_else(|| init.get_one::<String>("dir"));
    let project_dir = resolve_project_dir(dir.map(String::as_str).map(OsStr::new))?;
    let stdin_terminal = io::stdin().is_terminal();
    let mut reader = BufReader::new(io::stdin());
    let selection = select_record_types(name, &mut reader, color_enabled(root))?;
    let request = InitRequest {
        project_dir,
        project_name: name.clone(),
        force: init.get_flag("force"),
    };
    if stdin_terminal {
        let mut out = io::stdout();
        initialize_selected_prompted(request, &selection, &mut reader, &mut out).map(|_outcome| ())
    } else {
        initialize_selected(request, &selection).map(|_outcome| ())
    }
}

/// Where the project directory was selected from.
enum ProjectDirSource {
    /// An explicit `--dir` value.
    Explicit(std::ffi::OsString),
    /// The `PAPYRUS_DIR` environment variable.
    Environment(std::ffi::OsString),
    /// The process working directory.
    Current(PathBuf),
}

/// Resolves the project directory from `--dir`, `PAPYRUS_DIR`, or the working directory.
fn project_dir_source(explicit: Option<&OsStr>) -> Result<ProjectDirSource, std::io::Error> {
    match explicit {
        Some(value) => Ok(ProjectDirSource::Explicit(value.to_os_string())),
        None => match std::env::var_os("PAPYRUS_DIR") {
            Some(value) => Ok(ProjectDirSource::Environment(value)),
            None => std::env::current_dir().map(ProjectDirSource::Current),
        },
    }
}

fn select_record_types(
    project_name: &str,
    reader: &mut impl BufRead,
    color: bool,
) -> Result<InitSelection, InitError> {
    validate_name(project_name)
        .map_err(|reason| InitError::Validation(vec![format!("project_name: {reason}")]))?;
    let mut config = papyrus_core::seed::seed_config()
        .map_err(|error| InitError::Runtime(format!("compiled Seed is invalid: {error}")))?;
    config.project_name = project_name.to_owned();
    let mut state = SelectorState::from_config(&config);
    if interactive_available() {
        let mut keys = ByteKeySource::new(io::stdin());
        let mut mode = SttyTerminalMode::new();
        let mut sizes = SttySizeSource;
        let mut out = io::stdout();
        if let Some(selection) = selector::run(
            &mut state, &mut keys, &mut mode, &mut sizes, &mut out, color,
        )? {
            return Ok(selection);
        }
    }
    let stdin_terminal = io::stdin().is_terminal();
    let mut sizes = SttySizeSource;
    let width = usize::from(sizes.size().unwrap_or_default().cols);
    let mut out = io::stdout();
    selector::confirm_degraded(&mut state, stdin_terminal, reader, &mut out, width).map_err(runtime)
}

fn resolve_project_dir(explicit: Option<&OsStr>) -> Result<PathBuf, InitError> {
    match project_dir_source(explicit).map_err(runtime)? {
        ProjectDirSource::Explicit(value) | ProjectDirSource::Environment(value) => {
            let value = value.into_string().map_err(|_| {
                InitError::Validation(vec!["--dir: must be valid UTF-8".to_owned()])
            })?;
            validated_project_dir(&value)
        }
        ProjectDirSource::Current(path) => Ok(path),
    }
}

fn validated_project_dir(value: &str) -> Result<PathBuf, InitError> {
    papyrus_core::init::validate_project_path(value)
        .map_err(|reason| InitError::Validation(vec![format!("--dir: {reason}")]))?;
    Ok(PathBuf::from(value))
}

fn runtime(error: std::io::Error) -> InitError {
    InitError::Runtime(error.to_string())
}

/// Returns whether ANSI colour output is enabled for this run.
pub(crate) fn color_enabled(root: &ArgMatches) -> bool {
    !root.get_flag("no-color") && std::env::var_os("NO_COLOR").is_none()
}

/// A command failure with its process exit code.
enum CliError {
    /// A project initialization failure.
    Init(InitError),
    /// A configuration loading failure.
    Config(ConfigError),
    /// A backlog record loading or rendering failure.
    Record(RecordError),
}

impl CliError {
    fn exit_code(&self) -> u8 {
        match self {
            Self::Init(error) => error.exit_code(),
            Self::Config(error) => error.exit_code(),
            Self::Record(error) => error.exit_code(),
        }
    }
}

impl From<InitError> for CliError {
    fn from(error: InitError) -> Self {
        Self::Init(error)
    }
}

impl From<ConfigError> for CliError {
    fn from(error: ConfigError) -> Self {
        Self::Config(error)
    }
}

impl From<RecordError> for CliError {
    fn from(error: RecordError) -> Self {
        Self::Record(error)
    }
}

fn report(error: &CliError) {
    match error {
        CliError::Init(InitError::Validation(diagnostics))
        | CliError::Config(ConfigError::Validation(diagnostics)) => {
            for diagnostic in diagnostics {
                eprintln!("error: {diagnostic}");
            }
        }
        CliError::Init(InitError::Interrupted) => eprintln!("{}", InitError::Interrupted),
        CliError::Init(other) => eprintln!("error: {other}"),
        CliError::Config(other) => eprintln!("error: {other}"),
        CliError::Record(other) => eprintln!("error: {other}"),
    }
}

#[cfg(test)]
mod tests {
    use crate::{color_enabled, command};

    #[test]
    fn should_disable_colour_when_no_color_is_requested() {
        let matches = command()
            .try_get_matches_from(["papyrus", "--no-color", "config", "list"])
            .expect("test arguments are valid");
        assert!(!color_enabled(&matches));
    }
}
