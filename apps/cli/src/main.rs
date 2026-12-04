//! Papyrus command-line interface.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::{InitError, InitRequest, initialize};

fn main() -> ExitCode {
    let matches = match command().try_get_matches() {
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

fn command() -> Command {
    Command::new("papyrus")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Papyrus project and record tooling")
        .arg(
            Arg::new("dir")
                .long("dir")
                .value_name("PATH")
                .help("Project directory")
                .global(true),
        )
        .subcommand(
            Command::new("init")
                .about("Initialize a Papyrus project")
                .arg(Arg::new("name").value_name("NAME").required(true))
                .arg(
                    Arg::new("force")
                        .long("force")
                        .action(ArgAction::SetTrue)
                        .help("Replace an existing configuration"),
                ),
        )
}

fn run(matches: &ArgMatches) -> Result<(), InitError> {
    let Some((name, sub_matches)) = matches.subcommand() else {
        return Err(InitError::Usage("a command is required".to_owned()));
    };
    match name {
        "init" => run_init(matches, sub_matches),
        other => Err(InitError::Usage(format!("unknown command {other}"))),
    }
}

fn run_init(root: &ArgMatches, init: &ArgMatches) -> Result<(), InitError> {
    let name = init
        .get_one::<String>("name")
        .ok_or_else(|| InitError::Usage("init requires NAME".to_owned()))?;
    let dir = root
        .get_one::<String>("dir")
        .or_else(|| init.get_one::<String>("dir"));
    let project_dir = resolve_project_dir(dir.map(String::as_str))?;
    initialize(InitRequest {
        project_dir,
        project_name: name.clone(),
        force: init.get_flag("force"),
    })
    .map(|_outcome| ())
}

fn resolve_project_dir(explicit: Option<&str>) -> Result<PathBuf, InitError> {
    let raw = match explicit {
        Some(value) => value.to_owned(),
        None => match std::env::var_os("PAPYRUS_DIR") {
            Some(value) => value.into_string().map_err(|_| {
                InitError::Validation(vec!["--dir: must be valid UTF-8".to_owned()])
            })?,
            None => return std::env::current_dir().map_err(runtime),
        },
    };
    papyrus_core::init::validate_project_path(&raw)
        .map_err(|reason| InitError::Validation(vec![format!("--dir: {reason}")]))?;
    Ok(PathBuf::from(raw))
}

fn runtime(error: std::io::Error) -> InitError {
    InitError::Runtime(error.to_string())
}

fn report(error: &InitError) {
    match error {
        InitError::Validation(diagnostics) => {
            for diagnostic in diagnostics {
                eprintln!("error: {diagnostic}");
            }
        }
        _ => eprintln!("error: {error}"),
    }
}
