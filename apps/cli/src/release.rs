//! The release command family and its view.

use clap::{Arg, ArgMatches, Command};
use papyrus_core::backlog::release::Release;

use crate::{CliError, InitError, config, view};

pub(super) fn command() -> Command {
    Command::new("release").about("Manage releases").subcommand(
        Command::new("view").about("View one release").arg(
            Arg::new("id")
                .value_name("ID")
                .required(true)
                .help("Release identifier"),
        ),
    )
}

pub(super) fn run_release(
    root: &ArgMatches,
    release: &ArgMatches,
    loaded: Option<config::LoadedProject>,
) -> Result<(), CliError> {
    let (project_dir, loaded) =
        loaded.expect("release is a normal surface; the dispatch gate loads its configuration");
    let Some(("view", view_matches)) = release.subcommand() else {
        return Err(InitError::Usage("release requires a command".to_owned()).into());
    };
    let id = view_matches
        .get_one::<String>("id")
        .ok_or_else(|| InitError::Usage("release view requires an identifier".to_owned()))?;
    let record = Release::load(&project_dir, loaded.effective(), id)?;
    println!("{}", record.render(view::format(root))?);
    Ok(())
}
