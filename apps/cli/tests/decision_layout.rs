//! Integration tests for decision-corpus validation at configuration load.

// TASK-005: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;

use std::fs;
use std::path::PathBuf;

use common::{TempProject, assert_success, config_text, run};

const BASE: &str = include_str!("../../test-fixtures/config/base.yml");
const ADR_TYPE: &str = "  adr:\n    prefix: ADR\n    directory: adr\n";
const BDR_TYPE: &str = "  bdr:\n    prefix: BDR\n    directory: bdr\n";
const DTEST_TYPE: &str = "  dtest:\n    prefix: DTS\n    directory: dtest\n";

fn write_config(project: &TempProject, types: &[&str]) {
    let body = format!("decision_types:\n{}", types.concat());
    fs::write(project.config_path(), format!("{BASE}{body}")).expect("configuration is written");
}

fn write_decision(project: &TempProject, relative: &str, identifier: &str) -> PathBuf {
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

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_two_type_decisions(project: &TempProject) -> (PathBuf, PathBuf, Vec<u8>, Vec<u8>) {
    let adr = write_decision(project, "decisions/adr/ADR-001-test.md", "ADR-001");
    let bdr = write_decision(project, "decisions/bdr/BDR-001-test.md", "BDR-001");
    let adr_content = fs::read(&adr).expect("decision reads");
    let bdr_content = fs::read(&bdr).expect("decision reads");
    (adr, bdr, adr_content, bdr_content)
}

#[test]
fn should_reject_a_normal_command_and_keep_the_repair_surface_for_a_misplaced_decision() {
    let project = TempProject::new();
    write_config(&project, &[ADR_TYPE]);
    write_decision(&project, "decisions/nested/ADR-001-test.md", "ADR-001");

    let output = run(&project, &["init", "demo"]);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
    assert!(stderr(&output).contains("ADR-001"), "{}", stderr(&output));

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    assert!(String::from_utf8_lossy(&list.stdout).contains("decision_types.adr.prefix: ADR"));
}

#[test]
fn should_keep_the_root_decision_and_create_nothing_when_a_second_type_is_rejected() {
    let project = TempProject::new();
    write_config(&project, &[ADR_TYPE]);
    let decision = write_decision(&project, "decisions/ADR-001-test.md", "ADR-001");
    let before = fs::read(&decision).expect("decision reads");
    write_config(&project, &[ADR_TYPE, BDR_TYPE]);
    let configuration = config_text(&project);

    let output = run(&project, &["init", "demo"]);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(
        stdout.contains("decision_types.bdr.prefix: BDR"),
        "stdout: {stdout}"
    );
    assert!(!project.path().join("decisions/bdr").exists());
    assert_eq!(fs::read(&decision).expect("decision reads"), before);
    assert_eq!(config_text(&project), configuration);
}

// AC-4 and AC-6 strict acceptance, beyond the tolerant `config list` surface,
// is proven by the core unit tests
// `should_accept_removing_an_empty_type_and_adding_a_type` and
// `should_accept_decisions_in_their_type_directories_when_several_types_are_configured`;
// this file covers the tolerant load and the no-move guarantee. TC-220's
// command-family and new-record assertions are deferred with the decision
// commands, which are outside TASK-005 scope.
#[test]
fn should_accept_a_third_type_without_moving_existing_decisions() {
    let project = TempProject::new();
    write_config(&project, &[ADR_TYPE, BDR_TYPE]);
    let (adr, bdr, adr_before, bdr_before) = write_two_type_decisions(&project);
    write_config(&project, &[ADR_TYPE, BDR_TYPE, DTEST_TYPE]);

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    assert!(String::from_utf8_lossy(&list.stdout).contains("decision_types.dtest.prefix: DTS"));
    assert_eq!(fs::read(&adr).expect("decision reads"), adr_before);
    assert_eq!(fs::read(&bdr).expect("decision reads"), bdr_before);
}

#[test]
fn should_accept_removing_an_empty_type_through_a_normal_load() {
    let project = TempProject::new();
    write_config(&project, &[ADR_TYPE, BDR_TYPE, DTEST_TYPE]);
    let decision = write_decision(&project, "decisions/adr/ADR-001-test.md", "ADR-001");
    let before = fs::read(&decision).expect("decision reads");
    write_config(&project, &[ADR_TYPE, BDR_TYPE]);

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(!stdout.contains("decision_types.dtest"), "stdout: {stdout}");
    assert_eq!(fs::read(&decision).expect("decision reads"), before);
}

#[test]
fn should_reject_removing_a_type_that_still_has_decisions() {
    let project = TempProject::new();
    write_config(&project, &[ADR_TYPE, BDR_TYPE]);
    let (adr, bdr, adr_before, bdr_before) = write_two_type_decisions(&project);
    write_config(&project, &[ADR_TYPE]);

    let output = run(&project, &["init", "demo"]);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    assert_eq!(fs::read(&adr).expect("decision reads"), adr_before);
    assert_eq!(fs::read(&bdr).expect("decision reads"), bdr_before);
}

#[test]
fn should_reject_an_invalid_decision_type_slug_and_still_list_tolerantly() {
    let project = TempProject::new();
    write_config(
        &project,
        &["  config:\n    prefix: CFG\n    directory: cfg\n"],
    );

    let output = run(&project, &["init", "demo"]);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("decision_types.config"),
        "{}",
        stderr(&output)
    );

    assert_success(&run(&project, &["config", "list"]));
}
