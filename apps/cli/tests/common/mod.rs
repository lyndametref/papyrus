//! Shared fixture and process helpers for the CLI integration tests.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// A unique temporary project directory removed when dropped.
pub struct TempProject {
    path: PathBuf,
}

impl TempProject {
    /// Creates an empty unique temporary project directory.
    #[must_use]
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("papyrus-cli-{}-{nanos}-{id}", std::process::id()));
        fs::create_dir_all(&path).expect("temporary project is created");
        Self { path }
    }

    /// Returns the directory path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the configuration file path.
    #[must_use]
    pub fn config_path(&self) -> PathBuf {
        self.path.join("papyrus.config.yml")
    }
}

impl Default for TempProject {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Runs the binary against an explicit project directory.
pub fn run_at(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .arg("--dir")
        .arg(directory)
        .args(args)
        .output()
        .expect("papyrus binary runs")
}

/// Runs the binary against a temporary project.
pub fn run(project: &TempProject, args: &[&str]) -> Output {
    run_at(project.path(), args)
}

/// Asserts that a command exited successfully.
pub fn assert_success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Creates an initialized temporary project.
pub fn initialized() -> TempProject {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    project
}

/// A test-local `simple-record` document type shared by the view and list tests.
pub const WIDGET_TYPES: &str = "  widget:
    prefix: WGT
    directory: widgets/
    fields:
      - key: summary
        heading: Summary
        kind: multiline
        required: true
      - key: notes
        heading: Notes
        kind: multiline
        required: false
      - key: review_type
        kind: text
      - key: content
        heading: Content
        kind: multiline
      - key: tags
        heading: Tags
        kind: list
";

/// A test-local `grouped-record` document type shared by the view and list tests.
pub const BUNDLE_TYPES: &str = "  bundle:
    model: grouped-record
    prefix: BND
    directory: bundles/
    group:
      fields:
        - key: summary
          heading: Summary
          kind: multiline
    member:
      fields:
        - key: notes
          heading: Notes
          kind: multiline
";

/// A test-local `formatted-record` document type shared by the view and list tests.
pub const MOCK_TYPES: &str = "  mock:
    model: formatted-record
    prefix: MCK
    directory: mockups/
    fields: []
";

/// Creates a document project with the shared directories and document types.
pub fn document_project(document_types: &str) -> TempProject {
    let project = TempProject::new();
    let configuration = format!(
        "project_name: demo\nbacklog_directory: backlog/\ndecision_directory: decisions/\ndoc_directory: docs/\ndocument_types:\n{document_types}"
    );
    fs::write(project.config_path(), configuration).expect("configuration is written");
    project
}

/// The `adr` decision type used by the decision command tests.
pub const ADR_TYPE: &str = "  adr:\n    prefix: ADR\n    directory: adr\n";

/// The `bdr` decision type used by the decision command tests.
pub const BDR_TYPE: &str = "  bdr:\n    prefix: BDR\n    directory: bdr\n";

/// Creates a decision project with the shared directories and decision types.
pub fn decision_project(decision_types: &str) -> TempProject {
    let project = TempProject::new();
    let configuration = format!(
        "project_name: demo\nbacklog_directory: backlog/\ndecision_directory: decisions/\ndoc_directory: docs/\ndecision_types:\n{decision_types}"
    );
    fs::write(project.config_path(), configuration).expect("configuration is written");
    project
}

/// Builds a document record with the shared metadata used by the view fixtures.
pub fn document_record(id: &str, title: &str, extra: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: active\nlabels:\n  - alpha\nreferences:\n  - REQ-001\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T10:00:00Z'\n{extra}---\n{body}"
    )
}

/// Writes a fixture file under the project directory.
pub fn write_file(project: &TempProject, relative: &str, contents: &str) {
    let path = project.path().join(relative);
    fs::create_dir_all(path.parent().expect("fixture has a parent"))
        .expect("fixture folder is created");
    fs::write(path, contents).expect("fixture file is written");
}

/// Returns the captured standard output as UTF-8 text.
pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Parses the captured standard output as a JSON value.
pub fn json_stdout(output: &Output) -> serde_json::Value {
    serde_json::from_str(stdout(output).trim()).expect("output is json")
}

/// Asserts that `text` contains every `expected` fragment.
pub fn assert_contains_all(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "missing {fragment:?} in {text}");
    }
}

/// Asserts that root help lists each configured decision family and no shared command.
pub fn assert_decision_root_help(text: &str, slugs: &[&str]) {
    assert_contains_all(text, slugs);
    assert!(
        !text
            .lines()
            .any(|line| line.trim_start().starts_with("decision ")),
        "{text}"
    );
}

/// Returns the task identifiers from a task-list JSON response, in order.
pub fn listed_ids(output: &Output) -> Vec<String> {
    json_stdout(output)
        .as_array()
        .expect("task list json is an array")
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .expect("task list row carries an id")
                .to_owned()
        })
        .collect()
}

/// Runs `task list --json` with extra arguments and returns the listed identifiers.
pub fn filtered_ids(project: &TempProject, arguments: &[&str]) -> Vec<String> {
    let mut command = vec!["task", "list", "--json"];
    command.extend_from_slice(arguments);
    let output = run(project, &command);
    assert_success(&output);
    listed_ids(&output)
}

/// Asserts the labels, references, and dates shared by the full view fixtures.
pub fn assert_shared_view_fields(value: &serde_json::Value) {
    assert_eq!(value["labels"], serde_json::json!(["alpha", "beta"]));
    assert_eq!(
        value["references"],
        serde_json::json!(["REQ-002.002", "TECH-032"])
    );
    assert_eq!(value["created_date"], "2026-12-01T10:00:00Z");
    assert_eq!(value["updated_date"], "2026-12-02T11:30:00Z");
}

/// Reads the written configuration.
pub fn config_text(project: &TempProject) -> String {
    fs::read_to_string(project.config_path()).expect("configuration file reads")
}

/// Returns the sorted entry names of a folder under the project directory.
pub fn entry_names(project: &TempProject, relative: &str) -> Vec<std::ffi::OsString> {
    let mut names: Vec<std::ffi::OsString> = fs::read_dir(project.path().join(relative))
        .expect("the folder reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .collect();
    names.sort();
    names
}

/// Writes a managed decision file with a front-matter identifier.
// TASK-007: used by the decision and config-set test targets only; remove once
// the shared helpers are split per test target.
#[allow(dead_code)]
pub fn write_decision(project: &TempProject, relative: &str, identifier: &str) -> PathBuf {
    let path = project.path().join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("decision folder is created");
    }
    fs::write(
        &path,
        format!("---\nid: {identifier}\ntitle: Test\n---\n# Test\n"),
    )
    .expect("decision file is written");
    path
}

/// Returns the captured standard error as UTF-8 text.
// TASK-007: used by the decision and config-set test targets only; remove once
// the shared helpers are split per test target.
#[allow(dead_code)]
pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The captured result of a pseudo-terminal run.
pub struct PtyOutput {
    /// Status reported by `script`.
    pub status: ExitStatus,
    /// Everything written to the terminal.
    pub stdout: Vec<u8>,
    /// Everything written to standard error.
    pub stderr: Vec<u8>,
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Skips a PTY test when `script` is unavailable.
pub fn require_script() {
    assert!(
        Command::new("script").arg("--version").output().is_ok(),
        "PTY tests require `script` from util-linux; install it to run them on Linux"
    );
}

fn spawn_script(command: &str) -> Child {
    Command::new("script")
        .args(["-q", "-e", "-c", command, "/dev/null"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("script runs")
}

fn read_all(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = pipe.read_to_end(&mut buffer);
        buffer
    })
}

/// Waits for a child process, failing when it does not finish in time.
pub fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("pty process did not finish");
            }
        }
    }
}

/// Runs the binary under a pseudo-terminal, writing each chunk after a delay.
pub fn run_under_pty_chunks(project: &TempProject, args: &[&str], chunks: &[&[u8]]) -> PtyOutput {
    let arguments = args
        .iter()
        .map(|argument| shell_quote(argument))
        .collect::<Vec<_>>()
        .join(" ");
    let command = format!(
        "stty rows 24 cols 80; exec {} --dir {} {}",
        shell_quote(env!("CARGO_BIN_EXE_papyrus")),
        shell_quote(project.path().to_str().expect("project path is UTF-8")),
        arguments,
    );
    let mut child = spawn_script(&command);
    let mut stdin = child.stdin.take().expect("script stdin is piped");
    let out_reader = read_all(child.stdout.take().expect("script stdout is piped"));
    let err_reader = read_all(child.stderr.take().expect("script stderr is piped"));
    thread::sleep(Duration::from_millis(150));
    for (index, chunk) in chunks.iter().enumerate() {
        if index > 0 {
            thread::sleep(Duration::from_millis(500));
        }
        stdin.write_all(chunk).expect("pty input is written");
        stdin.flush().expect("pty input is flushed");
    }
    drop(stdin);
    PtyOutput {
        status: wait_for_exit(&mut child),
        stdout: out_reader.join().expect("stdout reader finishes"),
        stderr: err_reader.join().expect("stderr reader finishes"),
    }
}
