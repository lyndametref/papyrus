//! The task command family and its identifier shorthand.

use std::path::Path;

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::backlog::record::is_identifier;
use papyrus_core::backlog::task::Task;
use papyrus_core::model::Config;

use crate::{CliError, InitError, config, view};

pub(super) fn command() -> Command {
    Command::new("task")
        .about("Manage tasks")
        .subcommand(view_command())
        .arg(
            Arg::new("id")
                .value_name("ID")
                .help("Task identifier; shorthand for `view`"),
        )
        .args_conflicts_with_subcommands(true)
        .subcommand_precedence_over_arg(true)
}

fn view_command() -> Command {
    Command::new("view")
        .about("View one task")
        .arg(
            Arg::new("id")
                .value_name("ID")
                .required(true)
                .help("Task identifier"),
        )
        .arg(
            Arg::new("ac")
                .long("ac")
                .action(ArgAction::SetTrue)
                .help("Show only the acceptance criteria"),
        )
}

pub(super) fn run_task(
    root: &ArgMatches,
    task: &ArgMatches,
    loaded: Option<config::LoadedProject>,
) -> Result<(), CliError> {
    let (project_dir, loaded) =
        loaded.expect("task is a normal surface; the dispatch gate loads its configuration");
    if let Some(("view", view_matches)) = task.subcommand() {
        let id = view_matches
            .get_one::<String>("id")
            .ok_or_else(|| InitError::Usage("task view requires an identifier".to_owned()))?;
        return render(
            root,
            &project_dir,
            loaded.effective(),
            id,
            view_matches.get_flag("ac"),
        );
    }
    let id = task
        .get_one::<String>("id")
        .ok_or_else(|| InitError::Usage("task requires a command or an identifier".to_owned()))?;
    if !is_identifier(id, &loaded.effective().task_prefix) {
        return Err(InitError::Usage(format!("{id} is not a task identifier")).into());
    }
    render(root, &project_dir, loaded.effective(), id, false)
}

fn render(
    root: &ArgMatches,
    project_dir: &Path,
    config: &Config,
    id: &str,
    acceptance_criteria: bool,
) -> Result<(), CliError> {
    let task = Task::load(project_dir, config, id)?;
    println!(
        "{}",
        task.render(view::mode(acceptance_criteria), view::format(root))?
    );
    Ok(())
}
