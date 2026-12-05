//! The task command family and its identifier shorthand.

use std::path::Path;

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::backlog::record::is_identifier;
use papyrus_core::backlog::task::{FILTERS, SortField, Task, TaskListOptions};
use papyrus_core::model::Config;

use crate::{CliError, InitError, config, view};

pub(super) fn command() -> Command {
    Command::new("task")
        .about("Manage tasks")
        .subcommand(list_command())
        .subcommand(view_command())
        .arg(
            Arg::new("id")
                .value_name("ID")
                .help("Task identifier; shorthand for `view`"),
        )
        .args_conflicts_with_subcommands(true)
        .subcommand_precedence_over_arg(true)
}

fn list_command() -> Command {
    let mut command = Command::new("list").about("List tasks");
    for spec in FILTERS {
        let mut argument = Arg::new(spec.field.name())
            .value_name(spec.value_name)
            .help(spec.help);
        if spec.long {
            argument = argument.long(spec.field.name());
        }
        command = command.arg(argument);
    }
    command
        .arg(
            Arg::new("limit")
                .long("limit")
                .value_name("N")
                .value_parser(clap::value_parser!(usize))
                .help("Show at most N rows"),
        )
        .arg(
            Arg::new("sort")
                .long("sort")
                .value_name("FIELD")
                .help(format!("Sort by {}", SortField::names())),
        )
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
    if let Some(("list", list_matches)) = task.subcommand() {
        return run_list(root, &project_dir, loaded.effective(), list_matches);
    }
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

fn run_list(
    root: &ArgMatches,
    project_dir: &Path,
    config: &Config,
    list: &ArgMatches,
) -> Result<(), CliError> {
    let options = list_options(list)?;
    let tasks = Task::list(project_dir, config, &options)?;
    let rendered = Task::render_list(&tasks, view::format(root))?;
    if !rendered.is_empty() {
        println!("{rendered}");
    }
    Ok(())
}

fn list_options(list: &ArgMatches) -> Result<TaskListOptions, CliError> {
    let mut options = TaskListOptions::default();
    if let Some(limit) = list.get_one::<usize>("limit") {
        options = options.with_limit(*limit);
    }
    if let Some(value) = list.get_one::<String>("sort") {
        let sort = SortField::parse(value).ok_or_else(|| {
            InitError::Usage(format!(
                "--sort {value} is not one of {}",
                SortField::names()
            ))
        })?;
        options = options.with_sort(sort);
    }
    for spec in FILTERS {
        if let Some(value) = list.get_one::<String>(spec.field.name()) {
            options = options.with_filter(spec.field, value.clone());
        }
    }
    Ok(options)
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
