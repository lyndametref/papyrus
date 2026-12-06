//! The configured decision-type command family and its view.

use clap::{Arg, ArgMatches, Command};
use papyrus_core::backlog::decision::Decision;

use crate::view::unknown_command;
use crate::{CliError, InitError, config, view};

/// Builds the command family for one configured decision type.
pub(super) fn command(slug: &str) -> Command {
    Command::new(slug.to_owned())
        .about(format!("Manage {slug} decisions."))
        .subcommand(
            Command::new("view").about("View one decision").arg(
                Arg::new("id")
                    .value_name("ID")
                    .required(true)
                    .help("Decision identifier"),
            ),
        )
        .subcommand_required(true)
}

/// Runs one configured decision-type command.
pub(super) fn run_decision(
    root: &ArgMatches,
    slug: &str,
    decision: &ArgMatches,
    loaded: Option<config::LoadedProject>,
) -> Result<(), CliError> {
    let (project_dir, loaded) =
        loaded.expect("decision is a normal surface; the dispatch gate loads its configuration");
    let config = loaded.effective();
    if !config.decision_types.contains_key(slug) {
        return Err(unknown_command(slug));
    }
    let Some(("view", view_matches)) = decision.subcommand() else {
        return Err(InitError::Usage(format!("{slug} requires a command")).into());
    };
    let id = view_matches
        .get_one::<String>("id")
        .ok_or_else(|| InitError::Usage(format!("{slug} view requires an identifier")))?;
    view::validate_identifier(id)?;
    let record = Decision::load(&project_dir, config, slug, id)?;
    println!("{}", record.render(view::format(root))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::command;

    #[test]
    fn should_accept_the_view_verb_with_an_identifier() {
        let parsed = command("adr")
            .try_get_matches_from(["adr", "view", "ADR-001"])
            .expect("view arguments are valid");
        let (_, view) = parsed.subcommand().expect("view subcommand exists");
        assert_eq!(
            view.get_one::<String>("id").map(String::as_str),
            Some("ADR-001")
        );
    }

    #[test]
    fn should_reject_a_bare_identifier_without_a_verb() {
        assert!(
            command("adr")
                .try_get_matches_from(["adr", "ADR-001"])
                .is_err()
        );
    }

    #[test]
    fn should_require_a_subcommand_for_the_family() {
        assert!(command("adr").try_get_matches_from(["adr"]).is_err());
    }
}
