//! Project initialization: interactive record-type selection and the write path.

mod preflight;
mod prompt;
mod selection;
pub mod selector;
mod write;

use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use crate::error::InitError;
use crate::model::Config;
use crate::seed;

pub use self::selection::InitSelection;

/// Name of the project configuration file.
pub const CONFIG_FILE_NAME: &str = "papyrus.config.yml";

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

/// Initializes a project with selected types and prompted overrides.
///
/// The prompts run before the assembled configuration is validated, and no
/// directory or file is written when a prompt or validation fails.
///
/// # Errors
///
/// Returns [`InitError::Validation`] for an invalid configuration,
/// [`InitError::Conflict`] when the configuration exists without `force`,
/// [`InitError::Interrupted`] when the prompt input ends, and
/// [`InitError::Runtime`] for a filesystem or serialization failure.
pub fn initialize_selected_prompted<R: BufRead, W: Write>(
    request: InitRequest,
    selection: &InitSelection,
    reader: &mut R,
    out: &mut W,
) -> Result<InitOutcome, InitError> {
    let mut configuration = build_configuration(&request.project_name, Some(selection))?;
    prompt::run(&mut configuration, reader, out).map_err(prompt_error)?;
    write::persist_configuration(request, configuration)
}

fn initialize_project(
    request: InitRequest,
    selection: Option<&InitSelection>,
) -> Result<InitOutcome, InitError> {
    let configuration = build_configuration(&request.project_name, selection)?;
    write::persist_configuration(request, configuration)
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
    Ok(config)
}

fn prompt_error(error: io::Error) -> InitError {
    match error.kind() {
        io::ErrorKind::UnexpectedEof => InitError::Interrupted,
        _ => InitError::Runtime(error.to_string()),
    }
}

fn runtime(error: io::Error) -> InitError {
    InitError::Runtime(error.to_string())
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

#[cfg(test)]
mod tests {
    use super::{
        CONFIG_FILE_NAME, InitRequest, InitSelection, initialize, initialize_selected,
        initialize_selected_prompted, validate_project_path,
    };
    use crate::error::InitError;
    use crate::storage::write_new_then_rename;
    use crate::test_support::TestDir;
    use std::fs;
    use std::io::Cursor;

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
    fn should_write_the_prompted_values_when_initialization_is_prompted() {
        let dir = TestDir::new();
        let mut selection = InitSelection::none();
        selection.insert_decision("adr".to_owned());
        selection.insert_document("audit".to_owned());
        let input = concat!(
            "WORK\n",
            "\n",
            "\n",
            "AD\n",
            "architecture\n",
            "AUDIT\n",
            "checks/\n",
            "work/\n",
            "decisions/\n",
            "documentation/\n",
        );
        let mut reader = Cursor::new(input.as_bytes().to_vec());
        let mut out = Vec::new();
        let outcome =
            initialize_selected_prompted(request(&dir, "demo"), &selection, &mut reader, &mut out)
                .expect("prompted init should succeed");
        assert_eq!(outcome.configuration.task_prefix, "WORK");
        assert_eq!(outcome.configuration.decision_types["adr"].prefix, "AD");
        assert_eq!(
            outcome.configuration.document_types["audit"].directory,
            "checks/"
        );
        assert_eq!(outcome.configuration.backlog_directory, "work/");
        assert!(dir.path().join("work/tasks").is_dir());
        assert!(dir.path().join("documentation/checks").is_dir());
        assert!(dir.path().join("decisions").is_dir());
        let text =
            fs::read_to_string(dir.path().join(CONFIG_FILE_NAME)).expect("configuration reads");
        assert!(text.contains("task_prefix: WORK"), "yaml: {text}");
        assert!(text.contains("directory: checks/"), "yaml: {text}");
        let parsed: crate::model::Config =
            serde_yaml::from_str(&text).expect("configuration parses");
        crate::validation::validate(&parsed).expect("configuration validates");
    }

    #[test]
    fn should_write_nothing_when_the_prompted_configuration_fails_validation() {
        let dir = TestDir::new();
        let mut reader = Cursor::new(vec![b'\n'; 6]);
        let mut out = Vec::new();
        let error = initialize_selected_prompted(
            request(&dir, "../escape"),
            &InitSelection::none(),
            &mut reader,
            &mut out,
        )
        .expect_err("an invalid project name must fail validation");
        assert!(matches!(error, InitError::Validation(_)));
        assert!(!dir.path().join(CONFIG_FILE_NAME).exists());
        assert!(!dir.path().join("backlog").exists());
        assert!(!dir.path().join("docs").exists());
        assert!(!dir.path().join("decisions").exists());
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
        let error = write_new_then_rename(&temporary, &destination, b"new")
            .expect_err("creation must fail");
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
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
