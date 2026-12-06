//! Configuration command family and the startup dispatch gate.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use clap::{Arg, ArgMatches, Command};
use papyrus_core::config::{ConfigError, ConfigOutcome, LoadMode, LoadedConfig};

use crate::startup::StartupOptions;
use crate::{CliError, InitError, ProjectDirSource, project_dir_source};

const LEAF_SELECTOR_HELP: &str = "Dotted selector path of one configuration leaf";
const KEY_SELECTOR_HELP: &str = "Dotted selector path of one scalar or collection key";

pub(super) fn command() -> Command {
    Command::new("config")
        .about("Inspect and edit project configuration")
        .subcommand(Command::new("list").about("List the effective configuration"))
        .subcommand(
            Command::new("get")
                .about("Print the effective value of one configuration leaf")
                .arg(selector_arg(LEAF_SELECTOR_HELP)),
        )
        .subcommand(
            Command::new("set")
                .about("Set one configuration value")
                .arg(selector_arg(LEAF_SELECTOR_HELP))
                .arg(
                    Arg::new("value")
                        .value_name("VALUE")
                        .required(true)
                        .help("YAML scalar, or comma-separated slots list"),
                ),
        )
        .subcommand(
            Command::new("unset")
                .about("Remove one configuration key so its default applies")
                .arg(selector_arg(KEY_SELECTOR_HELP)),
        )
}

fn selector_arg(help: &'static str) -> Arg {
    Arg::new("selector")
        .value_name("SELECTOR")
        .required(true)
        .help(help)
}

/// The configuration policy that applies to a dispatched command.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CommandSurface {
    /// A repair surface loads the configuration tolerantly.
    Repair,
    /// Every other command needs a valid configuration before it starts.
    Normal,
}

pub(super) fn command_surface(root: &ArgMatches, name: &str, sub: &ArgMatches) -> CommandSurface {
    match name {
        // `check` deliberately reserves its TECH-030 repair surface before the
        // command is implemented.
        "config" | "check" => CommandSurface::Repair,
        // `init --force` replaces an invalid configuration and a missing one is
        // bootstrapped; plain `init` against an existing configuration must
        // load it strictly before any init work runs.
        "init" if init_is_repair(root, sub) => CommandSurface::Repair,
        _ => CommandSurface::Normal,
    }
}

fn init_is_repair(root: &ArgMatches, init: &ArgMatches) -> bool {
    init.get_flag("force") || !has_configuration(root)
}

/// Returns whether the dispatch gate can resolve an existing configuration.
///
/// `init` writes the project configuration itself and does not read the
/// `--config` option, so an unresolvable path is treated as a bootstrap.
fn has_configuration(root: &ArgMatches) -> bool {
    resolve_config_path(explicit(root, "dir"), explicit(root, "config")).is_ok()
}

/// A project directory paired with its strictly loaded configuration.
pub(super) type LoadedProject = (PathBuf, LoadedConfig);

pub(super) fn dispatch<F>(
    root: &ArgMatches,
    surface: CommandSurface,
    work: F,
) -> Result<(), CliError>
where
    F: FnOnce(Option<LoadedProject>) -> Result<(), CliError>,
{
    let loaded = match surface {
        CommandSurface::Normal => Some(load_strict(root)?),
        CommandSurface::Repair => None,
    };
    work(loaded)
}

/// Loads the project configuration strictly, returning its project directory.
pub(super) fn load_strict(root: &ArgMatches) -> Result<LoadedProject, CliError> {
    let (project_dir, path) = resolve_config_path(explicit(root, "dir"), explicit(root, "config"))?;
    let loaded = papyrus_core::config::load(&project_dir, &path, LoadMode::Strict)?;
    Ok((project_dir, loaded))
}

/// Loads the configuration strictly for building the command tree.
///
/// The project directory and configuration path come from the TECH-002
/// lexical startup scan, before any command tree is built. A missing,
/// unreadable, or invalid configuration yields `None`; the root help then
/// lists only the built-in commands, and the dispatch gate still reports the
/// failure for every normal command.
pub(super) fn load_for_startup(options: &StartupOptions) -> Option<LoadedConfig> {
    let (project_dir, path) = resolve_config_path(options.dir(), options.config()).ok()?;
    papyrus_core::config::load(&project_dir, &path, LoadMode::Strict).ok()
}

pub(super) fn run_config(root: &ArgMatches, config: &ArgMatches) -> Result<(), CliError> {
    match config.subcommand() {
        Some(("list", _)) => run_list(root),
        Some(("get", get)) => run_get(root, get),
        Some(("set", set)) => run_set(root, set),
        Some(("unset", unset)) => run_unset(root, unset),
        _ => Err(InitError::Usage("config requires a subcommand".to_owned()).into()),
    }
}

fn run_list(root: &ArgMatches) -> Result<(), CliError> {
    let loaded = load_tolerant(root)?;
    if json_requested(root) {
        let json = loaded
            .list_json()
            .map_err(|error| ConfigError::Serialization(error.to_string()))?;
        println!("{json}");
    } else {
        for line in loaded.list_lines() {
            println!("{line}");
        }
    }
    Ok(())
}

fn run_get(root: &ArgMatches, get: &ArgMatches) -> Result<(), CliError> {
    let selector = get
        .get_one::<String>("selector")
        .ok_or_else(|| InitError::Usage("config get requires one selector".to_owned()))?;
    let loaded = load_tolerant(root)?;
    if json_requested(root) {
        println!("{}", loaded.get_json(selector)?);
    } else {
        println!("{}", loaded.get_text(selector)?);
    }
    Ok(())
}

fn run_set(root: &ArgMatches, set: &ArgMatches) -> Result<(), CliError> {
    let selector = set
        .get_one::<String>("selector")
        .ok_or_else(|| InitError::Usage("config set requires one selector".to_owned()))?;
    let value = set
        .get_one::<String>("value")
        .ok_or_else(|| InitError::Usage("config set requires one value".to_owned()))?;
    let (project_dir, path) = resolve_config_path(explicit(root, "dir"), explicit(root, "config"))?;
    let mut loaded = load_tolerant_at(&project_dir, &path)?;
    let outcome = loaded.set(&project_dir, &path, selector, value)?;
    print_outcome(root, &outcome)
}

fn run_unset(root: &ArgMatches, unset: &ArgMatches) -> Result<(), CliError> {
    let selector = unset
        .get_one::<String>("selector")
        .ok_or_else(|| InitError::Usage("config unset requires one selector".to_owned()))?;
    let (project_dir, path) = resolve_config_path(explicit(root, "dir"), explicit(root, "config"))?;
    let mut loaded = load_tolerant_at(&project_dir, &path)?;
    let outcome = loaded.unset(&project_dir, &path, selector)?;
    print_outcome(root, &outcome)
}

fn print_outcome(root: &ArgMatches, outcome: &ConfigOutcome) -> Result<(), CliError> {
    if json_requested(root) {
        let json = outcome
            .json()
            .map_err(|error| ConfigError::Serialization(error.to_string()))?;
        println!("{json}");
    } else {
        println!("{}", outcome.line());
    }
    if let Some(note) = outcome.note() {
        eprintln!("warning: {note}");
    }
    Ok(())
}

fn load_tolerant(root: &ArgMatches) -> Result<LoadedConfig, CliError> {
    let (project_dir, path) = resolve_config_path(explicit(root, "dir"), explicit(root, "config"))?;
    load_tolerant_at(&project_dir, &path)
}

fn load_tolerant_at(project_dir: &Path, path: &Path) -> Result<LoadedConfig, CliError> {
    let loaded = papyrus_core::config::load(project_dir, path, LoadMode::Tolerant)?;
    // `--json` shapes the stdout payload only: warnings are diagnostics and
    // stay plain text on stderr, matching the CLI error report.
    for warning in loaded.warnings() {
        eprintln!("warning: unknown attribute {warning}");
    }
    Ok(loaded)
}

fn json_requested(root: &ArgMatches) -> bool {
    root.get_flag("json")
}

/// Returns the string value of a global option from parsed arguments.
fn explicit<'a>(root: &'a ArgMatches, id: &str) -> Option<&'a OsStr> {
    root.get_one::<String>(id)
        .map(String::as_str)
        .map(OsStr::new)
}

fn resolve_config_path(
    dir: Option<&OsStr>,
    config: Option<&OsStr>,
) -> Result<(PathBuf, PathBuf), ConfigError> {
    let project_dir = resolve_config_project_dir(dir)?;
    let candidate = config_candidate(config, &project_dir);
    let resolved = canonicalize_config(&candidate)?;
    if !resolved.starts_with(&project_dir) {
        return Err(ConfigError::Io(format!(
            "configuration path {} is outside the project directory {}",
            resolved.display(),
            project_dir.display()
        )));
    }
    if !resolved.is_file() {
        return Err(missing_configuration(&resolved));
    }
    Ok((project_dir, resolved))
}

fn config_candidate(config: Option<&OsStr>, project_dir: &Path) -> PathBuf {
    let explicit = config
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("PAPYRUS_CONFIG").map(PathBuf::from));
    match explicit {
        Some(path) if path.is_absolute() => path,
        Some(path) => project_dir.join(path),
        None => project_dir.join(papyrus_core::init::CONFIG_FILE_NAME),
    }
}

fn canonicalize_config(candidate: &Path) -> Result<PathBuf, ConfigError> {
    match std::fs::canonicalize(candidate) {
        Ok(path) => Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(missing_configuration(candidate))
        }
        Err(error) => Err(ConfigError::Io(format!("{}: {error}", candidate.display()))),
    }
}

fn resolve_config_project_dir(dir: Option<&OsStr>) -> Result<PathBuf, ConfigError> {
    let raw = match project_dir_source(dir).map_err(config_runtime)? {
        ProjectDirSource::Explicit(value) | ProjectDirSource::Environment(value) => {
            PathBuf::from(value)
        }
        ProjectDirSource::Current(path) => path,
    };
    std::fs::canonicalize(&raw)
        .map_err(|error| ConfigError::Io(format!("{}: {error}", raw.display())))
}

fn missing_configuration(path: &Path) -> ConfigError {
    ConfigError::Io(format!(
        "no configuration at {}; papyrus init creates the configuration",
        path.display()
    ))
}

fn config_runtime(error: std::io::Error) -> ConfigError {
    ConfigError::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use clap::ArgMatches;
    use papyrus_core::config::ConfigError;

    use crate::{CliError, command};

    use super::{CommandSurface, command_surface, dispatch};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    // TASK-004: the dispatch gate is private to the binary, so its unit test
    // uses an in-crate directory; configuration fixtures live in
    // `apps/test-fixtures/config/`.
    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock is after the epoch")
                .as_nanos();
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "papyrus-cli-unit-{}-{nanos}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("temporary project is created");
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn config_list_matches(dir: &Path) -> ArgMatches {
        let config = dir.join("papyrus.config.yml");
        command()
            .try_get_matches_from([
                "papyrus",
                "--dir",
                dir.to_str().expect("test path is UTF-8"),
                "--config",
                config.to_str().expect("test config path is UTF-8"),
                "config",
                "list",
            ])
            .expect("test arguments are valid")
    }

    fn init_matches(dir: &Path, args: &[&str]) -> ArgMatches {
        let mut argv = vec![
            "papyrus",
            "--dir",
            dir.to_str().expect("test path is UTF-8"),
            "init",
        ];
        argv.extend_from_slice(args);
        command()
            .try_get_matches_from(argv)
            .expect("test arguments are valid")
    }

    fn surface_of(matches: &ArgMatches) -> CommandSurface {
        let (name, sub) = matches.subcommand().expect("subcommand exists");
        command_surface(matches, name, sub)
    }

    #[test]
    fn should_fail_closed_before_command_work_for_a_non_repair_command_with_an_invalid_configuration()
     {
        let dir = TestDir::new();
        fs::write(
            dir.path().join("papyrus.config.yml"),
            "document_types: {}\n",
        )
        .expect("configuration is written");
        let matches = config_list_matches(dir.path());
        let error = dispatch(&matches, CommandSurface::Normal, |_| {
            panic!("command work must not run")
        })
        .expect_err("invalid configuration is rejected");
        assert_eq!(error.exit_code(), 4);
        assert!(matches!(
            error,
            CliError::Config(ConfigError::Validation(_))
        ));
    }

    #[test]
    fn should_classify_plain_init_as_normal_when_a_configuration_exists() {
        let dir = TestDir::new();
        fs::write(dir.path().join("papyrus.config.yml"), "{}\n").expect("configuration is written");
        let matches = init_matches(dir.path(), &["demo"]);
        assert!(matches!(surface_of(&matches), CommandSurface::Normal));
    }

    #[test]
    fn should_classify_force_init_as_repair_when_a_configuration_exists() {
        let dir = TestDir::new();
        fs::write(dir.path().join("papyrus.config.yml"), "{}\n").expect("configuration is written");
        let matches = init_matches(dir.path(), &["demo", "--force"]);
        assert!(matches!(surface_of(&matches), CommandSurface::Repair));
    }

    #[test]
    fn should_classify_init_as_repair_when_the_configuration_is_absent() {
        let dir = TestDir::new();
        let matches = init_matches(dir.path(), &["demo"]);
        assert!(matches!(surface_of(&matches), CommandSurface::Repair));
    }

    #[test]
    fn should_classify_the_config_family_as_repair() {
        let matches = command()
            .try_get_matches_from(["papyrus", "config"])
            .expect("test arguments are valid");
        assert!(matches!(surface_of(&matches), CommandSurface::Repair));
    }

    #[test]
    fn should_classify_config_list_as_repair_and_other_commands_as_normal() {
        let dir = TestDir::new();
        let matches = config_list_matches(dir.path());
        assert!(matches!(surface_of(&matches), CommandSurface::Repair));
        let (_, sub) = matches.subcommand().expect("config subcommand exists");
        assert!(matches!(
            command_surface(&matches, "record", sub),
            CommandSurface::Normal
        ));
    }

    #[test]
    fn should_classify_check_as_repair() {
        let matches = command()
            .try_get_matches_from(["papyrus", "config"])
            .expect("test arguments are valid");
        let (_, sub) = matches.subcommand().expect("config subcommand exists");
        assert!(matches!(
            command_surface(&matches, "check", sub),
            CommandSurface::Repair
        ));
    }
}
