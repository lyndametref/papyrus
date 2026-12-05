//! The milestone command family and its view.

use clap::{Arg, ArgAction, ArgMatches, Command};
use papyrus_core::backlog::milestone::Milestone;

use crate::{CliError, InitError, config, view};

pub(super) fn command() -> Command {
    Command::new("milestone")
        .about("Manage milestones")
        .subcommand(
            Command::new("list").about("List milestones").arg(
                Arg::new("ready")
                    .long("ready")
                    .action(ArgAction::SetTrue)
                    .help("Show only open milestones whose remaining tasks can be worked on"),
            ),
        )
        .subcommand(
            Command::new("view")
                .about("View one milestone")
                .arg(
                    Arg::new("id")
                        .value_name("ID")
                        .required(true)
                        .help("Milestone identifier"),
                )
                .arg(
                    Arg::new("ac")
                        .long("ac")
                        .action(ArgAction::SetTrue)
                        .help("Show only the acceptance criteria"),
                ),
        )
}

pub(super) fn run_milestone(
    root: &ArgMatches,
    milestone: &ArgMatches,
    loaded: Option<config::LoadedProject>,
) -> Result<(), CliError> {
    let (project_dir, loaded) =
        loaded.expect("milestone is a normal surface; the dispatch gate loads its configuration");
    if let Some(("list", list_matches)) = milestone.subcommand() {
        let milestones = Milestone::list(
            &project_dir,
            loaded.effective(),
            list_matches.get_flag("ready"),
        )?;
        let rendered = Milestone::render_list(&milestones, view::format(root))?;
        if !rendered.is_empty() {
            println!("{rendered}");
        }
        return Ok(());
    }
    let Some(("view", view_matches)) = milestone.subcommand() else {
        return Err(InitError::Usage("milestone requires a command".to_owned()).into());
    };
    let id = view_matches
        .get_one::<String>("id")
        .ok_or_else(|| InitError::Usage("milestone view requires an identifier".to_owned()))?;
    let record = Milestone::load(&project_dir, loaded.effective(), id)?;
    println!(
        "{}",
        record.render(view::mode(view_matches.get_flag("ac")), view::format(root))?
    );
    Ok(())
}
