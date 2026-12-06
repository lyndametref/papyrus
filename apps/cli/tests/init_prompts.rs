//! Integration tests for the canonical init prefix and folder prompts.

// TASK-012: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;

#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

use common::pty::{require_script, run_under_pty_chunks};
use common::{TempProject, assert_success, config_text, run};

fn assert_prompted_yaml(project: &TempProject) {
    let text = config_text(project);
    assert!(text.contains("task_prefix: WORK"), "yaml: {text}");
    assert!(text.contains("backlog_directory: work/"), "yaml: {text}");
    assert!(
        text.contains("doc_directory: documentation/"),
        "yaml: {text}"
    );
    assert!(text.contains("  adr:"), "yaml: {text}");
    assert!(text.contains("prefix: ARC"), "yaml: {text}");
    assert!(text.contains("directory: architecture"), "yaml: {text}");
    assert!(text.contains("prefix: CHK"), "yaml: {text}");
    assert!(text.contains("directory: checks/"), "yaml: {text}");
    assert!(text.contains("prefix: SPEC"), "yaml: {text}");
    assert!(!text.contains("  bdr:"), "yaml: {text}");
    assert!(!text.contains("  glossary:"), "yaml: {text}");
}

fn assert_prompted_layout(project: &TempProject) {
    assert!(project.path().join("work/tasks").is_dir());
    assert!(project.path().join("documentation/checks").is_dir());
    assert!(project.path().join("documentation/spec").is_dir());
    assert!(project.path().join("decisions").is_dir());
    assert!(!project.path().join("docs").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn should_write_prompted_values_after_the_full_screen_checklist() {
    require_script();
    let project = TempProject::new();
    let mut keys = b"n jj jjjj \x04".to_vec();
    keys.extend_from_slice(
        b"WORK\n\n\nARC\narchitecture\nCHK\nchecks/\nSPEC\nspec/\nwork/\ndecisions/\ndocumentation/\n",
    );
    let output = run_under_pty_chunks(&project, &["init", "demo"], &[&keys]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_prompted_yaml(&project);
    assert_prompted_layout(&project);
}

#[cfg(target_os = "linux")]
#[test]
fn should_terminate_by_signal_when_ctrl_c_interrupts_a_prompt() {
    require_script();
    let project = TempProject::new();
    let output = run_under_pty_chunks(&project, &["init", "demo"], &[b"\x04", b"\x03"]);
    let terminated_by_sigint =
        output.status.signal() == Some(2) || output.status.code() == Some(130);
    assert!(
        terminated_by_sigint,
        "status: {:?}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let screen = String::from_utf8_lossy(&output.stdout);
    assert!(screen.contains("Task prefix [TASK]: "), "output: {screen}");
    // Canonical mode: the prompt path reads lines with `BufRead::read_line`
    // and never calls termios. Only the full-screen selector enters raw mode,
    // and it restores the original settings before these prompts run. The
    // SIGINT delivery asserted above also shows the kernel signal disposition
    // is active, which raw mode would suppress.
    assert!(!project.config_path().exists());
    assert!(!project.path().join("backlog").exists());
    assert!(!project.path().join("docs").exists());
    assert!(!project.path().join("decisions").exists());
}

#[test]
fn should_not_prompt_when_stdin_is_not_a_terminal() {
    let project = TempProject::new();
    let output = run(&project, &["init", "demo"]);
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("Task prefix"), "output: {stdout}");
    let text = config_text(&project);
    assert!(text.contains("task_prefix: TASK"), "yaml: {text}");
    assert!(text.contains("  adr:"), "yaml: {text}");
    assert!(text.contains("  audit:"), "yaml: {text}");
}
