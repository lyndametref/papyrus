//! Project initialization: interactive record-type selection and the write path.

mod preflight;
mod selection;
pub mod selector;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::InitError;
use crate::model::Config;
use crate::{seed, validation};

pub use self::selection::InitSelection;

/// Name of the project configuration file.
pub const CONFIG_FILE_NAME: &str = "papyrus.config.yml";

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// A request to initialize a Papyrus project.
#[derive(Debug, Clone)]
pub struct InitRequest {
    /// Project directory selected by `--dir`, `PAPYRUS_DIR`, or the working directory.
    pub project_dir: PathBuf,
    /// Project name stored in the generated configuration.
    pub project_name: String,
    /// Replace an existing configuration file completely.
    pub force: bool,
}

/// The result of a successful initialization.
#[derive(Debug)]
pub struct InitOutcome {
    /// The initialized project directory.
    pub project_dir: PathBuf,
    /// The generated configuration.
    pub configuration: Config,
    /// Path of the written configuration file.
    pub configuration_path: PathBuf,
}

/// Initializes a project from the compiled Seed.
///
/// The generated configuration is validated before any directory is created or
/// any file is written.
///
/// # Errors
///
/// Returns [`InitError::Validation`] for an invalid name or configuration,
/// [`InitError::Conflict`] when the configuration exists without `force`, and
/// [`InitError::Runtime`] for a filesystem or serialization failure.
pub fn initialize(request: InitRequest) -> Result<InitOutcome, InitError> {
    initialize_project(request, None)
}

/// Initializes a project with only the selected document and decision types.
///
/// The backlog families are always written and the assembled configuration is
/// validated before any directory is created or any file is written.
///
/// # Errors
///
/// Returns [`InitError::Validation`] for an invalid name or configuration,
/// [`InitError::Conflict`] when the configuration exists without `force`, and
/// [`InitError::Runtime`] for a filesystem or serialization failure.
pub fn initialize_selected(
    request: InitRequest,
    selection: &InitSelection,
) -> Result<InitOutcome, InitError> {
    initialize_project(request, Some(selection))
}

fn initialize_project(
    request: InitRequest,
    selection: Option<&InitSelection>,
) -> Result<InitOutcome, InitError> {
    let InitRequest {
        project_dir,
        project_name,
        force,
    } = request;
    let configuration = build_configuration(&project_name, selection)?;
    let requested_configuration = project_dir.join(CONFIG_FILE_NAME);
    if configuration_entry_exists(&requested_configuration) && !force {
        return Err(InitError::Conflict {
            path: requested_configuration,
        });
    }

    fs::create_dir_all(&project_dir).map_err(runtime)?;
    let project_dir = fs::canonicalize(&project_dir).map_err(runtime)?;
    let configuration_path = project_dir.join(CONFIG_FILE_NAME);
    let layout = preflight::layout_paths(&project_dir, &configuration);
    preflight::check(&project_dir, &layout, &configuration_path)?;
    create_layout(&layout)?;
    write_configuration(&project_dir, &configuration_path, &configuration)?;
    Ok(InitOutcome {
        project_dir,
        configuration,
        configuration_path,
    })
}

fn configuration_entry_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn build_configuration(
    project_name: &str,
    selection: Option<&InitSelection>,
) -> Result<Config, InitError> {
    let mut config = seed::seed_config()
        .map_err(|error| InitError::Runtime(format!("compiled Seed is invalid: {error}")))?;
    if let Some(selection) = selection {
        selection.retain(&mut config);
    }
    config.project_name = project_name.to_owned();
    validation::validate(&config).map_err(InitError::Validation)?;
    Ok(config)
}

/// Rejects a supplied project path that cannot be used.
///
/// A project path keeps ordinary path syntax but rejects empty values and
/// control characters.
///
/// # Errors
///
/// Returns a reason when the value is not a usable path.
pub fn validate_project_path(value: &str) -> Result<(), &'static str> {
    if value.trim().is_empty() {
        return Err("must not be empty");
    }
    if value.chars().any(char::is_control) {
        return Err("must not contain control characters");
    }
    Ok(())
}

fn create_layout(layout: &[PathBuf]) -> Result<(), InitError> {
    for path in layout {
        fs::create_dir_all(path).map_err(runtime)?;
    }
    Ok(())
}

fn write_configuration(project_dir: &Path, path: &Path, config: &Config) -> Result<(), InitError> {
    let yaml = serde_yaml::to_string(config)
        .map_err(|error| InitError::Runtime(format!("cannot serialize configuration: {error}")))?;
    let temporary = temporary_path(project_dir);
    write_atomically(&temporary, path, yaml.as_bytes())
}

fn write_atomically(
    temporary: &Path,
    destination: &Path,
    contents: &[u8],
) -> Result<(), InitError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(runtime)?;
    let result = file
        .write_all(contents)
        .and_then(|()| fs::rename(temporary, destination));
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result.map_err(runtime)
}

fn temporary_path(project_dir: &Path) -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    project_dir.join(format!(
        ".{CONFIG_FILE_NAME}.{}.{sequence}.tmp",
        std::process::id()
    ))
}

fn runtime(error: std::io::Error) -> InitError {
    InitError::Runtime(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        CONFIG_FILE_NAME, InitRequest, InitSelection, initialize, initialize_selected,
        validate_project_path, write_atomically,
    };
    use crate::error::InitError;
    use crate::test_support::TestDir;
    use std::fs;

    fn request(dir: &TestDir, name: &str) -> InitRequest {
        InitRequest {
            project_dir: dir.path().to_owned(),
            project_name: name.to_owned(),
            force: false,
        }
    }

    #[test]
    fn should_create_layout_and_configuration_when_directory_is_empty() {
        let dir = TestDir::new();
        let outcome = initialize(request(&dir, "demo")).expect("init should succeed");
        assert!(dir.path().join("backlog/tasks").is_dir());
        assert!(dir.path().join("backlog/milestones").is_dir());
        assert!(dir.path().join("backlog/releases").is_dir());
        assert!(dir.path().join("docs/audits").is_dir());
        assert!(dir.path().join("decisions").is_dir());
        assert!(!dir.path().join("backlog/archive").exists());
        assert_eq!(outcome.configuration.project_name, "demo");
        assert_eq!(outcome.configuration.document_types.len(), 9);
    }

    #[test]
    fn should_write_only_the_selected_document_and_decision_types() {
        let dir = TestDir::new();
        let mut selection = InitSelection::none();
        selection.insert_document("audit".to_owned());
        selection.insert_decision("adr".to_owned());
        let outcome = initialize_selected(request(&dir, "demo"), &selection)
            .expect("selected init should succeed");
        assert!(outcome.configuration.document_types.contains_key("audit"));
        assert!(
            !outcome
                .configuration
                .document_types
                .contains_key("glossary")
        );
        assert!(outcome.configuration.decision_types.contains_key("adr"));
        assert!(!outcome.configuration.decision_types.contains_key("bdr"));
        assert!(dir.path().join("backlog/tasks").is_dir());
        assert!(dir.path().join("backlog/milestones").is_dir());
        assert!(dir.path().join("backlog/releases").is_dir());
        assert!(dir.path().join("docs/audits").is_dir());
        assert!(!dir.path().join("docs/specs").exists());
        assert!(dir.path().join("decisions").is_dir());
    }

    #[test]
    fn should_return_conflict_and_keep_the_file_when_configuration_exists() {
        let dir = TestDir::new();
        initialize(request(&dir, "demo")).expect("first init should succeed");
        let path = dir.path().join(CONFIG_FILE_NAME);
        let before = fs::read(&path).expect("configuration exists");
        let error = initialize(request(&dir, "other")).expect_err("second init must conflict");
        assert!(matches!(error, InitError::Conflict { .. }));
        assert_eq!(fs::read(&path).expect("configuration exists"), before);
    }

    #[test]
    fn should_replace_configuration_completely_when_force_is_set() {
        let dir = TestDir::new();
        initialize(request(&dir, "demo")).expect("first init should succeed");
        let path = dir.path().join(CONFIG_FILE_NAME);
        fs::write(&path, "invalid: [").expect("invalid configuration is written");
        let mut forced = request(&dir, "other");
        forced.force = true;
        initialize(forced).expect("force init should succeed");
        let text = fs::read_to_string(&path).expect("configuration reads");
        assert!(text.contains("project_name: other"));
        assert!(!text.contains("invalid: ["));
    }

    #[test]
    fn should_reject_an_invalid_project_name_without_writing() {
        let dir = TestDir::new();
        let error = initialize(request(&dir, "../escape")).expect_err("name must be rejected");
        assert!(matches!(error, InitError::Validation(_)));
        assert!(!dir.path().join(CONFIG_FILE_NAME).exists());
        assert!(!dir.path().join("backlog").exists());
    }

    #[test]
    fn should_keep_a_preexisting_temporary_file_when_creation_fails() {
        let dir = TestDir::new();
        let temporary = dir.path().join("occupied.tmp");
        fs::write(&temporary, "keep").expect("preexisting temporary file is written");
        let destination = dir.path().join("destination.yml");
        let error =
            write_atomically(&temporary, &destination, b"new").expect_err("creation must fail");
        assert!(matches!(error, InitError::Runtime(_)));
        assert_eq!(
            fs::read_to_string(&temporary).expect("temporary file reads"),
            "keep"
        );
        assert!(!destination.exists());
    }

    #[test]
    fn should_reject_an_empty_project_path() {
        assert!(validate_project_path("  ").is_err());
    }

    #[test]
    fn should_reject_a_project_path_with_a_control_character() {
        assert!(validate_project_path("bad\npath").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn should_reject_a_configuration_symlink_that_escapes_the_project() {
        let dir = TestDir::new();
        let outside = TestDir::new();
        let outside_file = outside.path().join("target.yml");
        fs::write(&outside_file, "outside").expect("outside file is written");
        std::os::unix::fs::symlink(&outside_file, dir.path().join(CONFIG_FILE_NAME))
            .expect("configuration symlink is created");
        let mut forced = request(&dir, "demo");
        forced.force = true;
        let error = initialize(forced).expect_err("escaping configuration symlink is rejected");
        assert!(matches!(&error, InitError::Runtime(_)));
        assert_eq!(error.exit_code(), 1);
        assert_eq!(
            fs::read_to_string(&outside_file).expect("outside file reads"),
            "outside"
        );
        assert!(!dir.path().join("backlog").exists());
        assert!(!dir.path().join("docs").exists());
        assert!(!dir.path().join("decisions").exists());
    }

    #[cfg(unix)]
    #[test]
    fn should_reject_a_configured_root_symlink_that_escapes_the_project() {
        let dir = TestDir::new();
        let outside = TestDir::new();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("backlog"))
            .expect("root symlink is created");
        let error =
            initialize(request(&dir, "demo")).expect_err("escaping root symlink is rejected");
        assert!(matches!(&error, InitError::Runtime(_)));
        assert_eq!(error.exit_code(), 1);
        assert!(!outside.path().join("tasks").exists());
        assert!(!outside.path().join("milestones").exists());
        assert!(!dir.path().join(CONFIG_FILE_NAME).exists());
        assert!(!dir.path().join("docs").exists());
        assert!(!dir.path().join("decisions").exists());
    }

    #[cfg(unix)]
    #[test]
    fn should_replace_a_dangling_configuration_symlink_when_force_is_set() {
        let dir = TestDir::new();
        let dangling_target = dir.path().join("missing.yml");
        std::os::unix::fs::symlink(&dangling_target, dir.path().join(CONFIG_FILE_NAME))
            .expect("dangling configuration symlink is created");
        let mut forced = request(&dir, "demo");
        forced.force = true;
        initialize(forced).expect("dangling configuration symlink is replaced");
        let metadata =
            fs::symlink_metadata(dir.path().join(CONFIG_FILE_NAME)).expect("configuration exists");
        assert!(!metadata.file_type().is_symlink());
        assert!(!dangling_target.exists());
        let text =
            fs::read_to_string(dir.path().join(CONFIG_FILE_NAME)).expect("configuration reads");
        assert!(text.contains("project_name: demo"));
    }

    #[cfg(unix)]
    #[test]
    fn should_replace_a_configuration_symlink_without_following_it() {
        let dir = TestDir::new();
        let target = dir.path().join("real.yml");
        fs::write(&target, "keep").expect("target file is written");
        std::os::unix::fs::symlink(&target, dir.path().join(CONFIG_FILE_NAME))
            .expect("configuration symlink is created");
        let mut forced = request(&dir, "demo");
        forced.force = true;
        initialize(forced).expect("inside configuration symlink is replaced");
        let metadata =
            fs::symlink_metadata(dir.path().join(CONFIG_FILE_NAME)).expect("configuration exists");
        assert!(!metadata.file_type().is_symlink());
        assert_eq!(
            fs::read_to_string(&target).expect("target file reads"),
            "keep"
        );
    }
}
