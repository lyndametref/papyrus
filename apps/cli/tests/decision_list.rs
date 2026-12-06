//! Integration tests for listing the decisions of a configured type.

// TASK-026: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    ADR_TYPE, BDR_TYPE, TempProject, assert_contains_all, assert_decision_root_help,
    assert_success, config_text, decision_project, entry_names, json_stdout, run, stderr, stdout,
    write_file,
};

fn decision(id: &str, title: &str, status: &str, labels: &[&str]) -> String {
    let mut text = format!(
        "---\nid: {id}\ntitle: \"{title}\"\nstatus: {status}\nreferences:\n  - REQ-004.003\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T11:30:00Z'\n"
    );
    if !labels.is_empty() {
        text.push_str("labels:\n");
        for label in labels {
            text.push_str(&format!("  - {label}\n"));
        }
    }
    text.push_str(&format!("---\n# {title}\n\n## Decision\n\nUse it.\n"));
    text
}

fn adr_project() -> TempProject {
    decision_project(ADR_TYPE)
}

fn two_type_project() -> TempProject {
    decision_project(&format!("{ADR_TYPE}{BDR_TYPE}"))
}

fn write_mixed_corpus(project: &TempProject) {
    write_file(
        project,
        "decisions/adr/ADR-001.md",
        &decision(
            "ADR-001",
            "First decision",
            "proposed",
            &["architecture", "console"],
        ),
    );
    write_file(
        project,
        "decisions/adr/ADR-002.md",
        &decision("ADR-002", "Second decision", "accepted", &[]),
    );
    write_file(
        project,
        "decisions/adr/archive/ADR-003.md",
        &decision("ADR-003", "Archived decision", "rejected", &[]),
    );
    write_file(
        project,
        "decisions/bdr/BDR-001.md",
        &decision("BDR-001", "Business decision", "proposed", &[]),
    );
}

#[test]
fn should_list_each_active_adr_decision_in_plain_text() {
    let project = two_type_project();
    write_mixed_corpus(&project);

    let output = run(&project, &["adr", "list"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert_contains_all(
        &text,
        &[
            concat!(
                "ADR-001: First decision [architecture, console] | Type: adr",
                " | Status: proposed | Created: 2026-12-01T10:00:00Z",
                " | Updated: 2026-12-02T11:30:00Z",
            ),
            concat!(
                "ADR-002: Second decision | Type: adr | Status: accepted",
                " | Created: 2026-12-01T10:00:00Z | Updated: 2026-12-02T11:30:00Z",
            ),
        ],
    );
    for absent in ["BDR-001", "ADR-003", "rejected", "REQ-004.003"] {
        assert!(!text.contains(absent), "unexpected {absent:?} in {text}");
    }
}

#[test]
fn should_carry_the_same_active_adr_decisions_as_json() {
    let project = two_type_project();
    write_mixed_corpus(&project);

    let output = run(&project, &["adr", "list", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    let rows = value
        .as_array()
        .expect("the decision list json is an array");
    assert_eq!(rows.len(), 2, "{value}");
    assert_eq!(rows[0]["id"], "ADR-001");
    assert_eq!(rows[0]["title"], "First decision");
    assert_eq!(
        rows[0]["labels"],
        serde_json::json!(["architecture", "console"])
    );
    assert_eq!(rows[0]["type"], "adr");
    assert_eq!(rows[0]["status"], "proposed");
    assert_eq!(rows[0]["created_date"], "2026-12-01T10:00:00Z");
    assert_eq!(rows[0]["updated_date"], "2026-12-02T11:30:00Z");
    assert_eq!(rows[1]["id"], "ADR-002");
    assert_eq!(rows[1]["status"], "accepted");
}

#[test]
fn should_list_only_the_invoked_type_decisions() {
    let project = two_type_project();
    write_file(
        &project,
        "decisions/adr/ADR-001.md",
        &decision("ADR-001", "Architecture", "proposed", &[]),
    );
    write_file(
        &project,
        "decisions/bdr/BDR-001.md",
        &decision("BDR-001", "Business", "accepted", &[]),
    );

    let adr = run(&project, &["adr", "list"]);
    assert_success(&adr);
    assert_contains_all(&stdout(&adr), &["ADR-001"]);
    assert!(!stdout(&adr).contains("BDR-001"), "{}", stdout(&adr));

    let bdr = run(&project, &["bdr", "list"]);
    assert_success(&bdr);
    assert_contains_all(&stdout(&bdr), &["BDR-001"]);
    assert!(!stdout(&bdr).contains("ADR-001"), "{}", stdout(&bdr));
}

#[test]
fn should_read_the_decision_root_when_one_type_is_configured() {
    let project = adr_project();
    write_file(
        &project,
        "decisions/ADR-001.md",
        &decision("ADR-001", "Root decision", "proposed", &[]),
    );
    write_file(
        &project,
        "decisions/archive/ADR-002.md",
        &decision("ADR-002", "Archived root decision", "rejected", &[]),
    );

    let plain = run(&project, &["adr", "list"]);
    assert_success(&plain);
    let text = stdout(&plain);
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.contains("ADR-001: Root decision"), "{text}");
    assert!(!text.contains("ADR-002"), "{text}");

    let json = run(&project, &["adr", "list", "--json"]);
    assert_success(&json);
    assert_eq!(json_stdout(&json).as_array().expect("json list").len(), 1);
}

#[test]
fn should_print_nothing_when_the_type_has_no_active_decision() {
    let project = adr_project();
    write_file(
        &project,
        "decisions/archive/ADR-001.md",
        &decision("ADR-001", "Archived only", "rejected", &[]),
    );

    let plain = run(&project, &["adr", "list"]);
    assert_success(&plain);
    assert!(stdout(&plain).is_empty(), "{}", stdout(&plain));

    let json = run(&project, &["adr", "list", "--json"]);
    assert_success(&json);
    assert_eq!(json_stdout(&json), serde_json::json!([]));
}

#[test]
fn should_reject_an_unconfigured_type_list_as_a_usage_error() {
    let project = adr_project();
    let output = run(&project, &["bdr", "list"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_not_expose_a_shared_decision_list_command() {
    let project = two_type_project();
    let output = run(&project, &["decision", "list"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_list_each_configured_family_with_the_list_verb_in_help() {
    let project = two_type_project();
    let root = run(&project, &["--help"]);
    assert_success(&root);
    assert_decision_root_help(&stdout(&root), &["adr", "bdr"]);

    for slug in ["adr", "bdr"] {
        let family = run(&project, &[slug, "--help"]);
        assert_success(&family);
        assert!(stdout(&family).contains("list"), "{}", stdout(&family));
    }
}

#[test]
fn should_write_no_file_when_listing_decisions() {
    let project = two_type_project();
    let adr = decision("ADR-001", "Architecture", "proposed", &["alpha"]);
    let bdr = decision("BDR-001", "Business", "accepted", &[]);
    write_file(&project, "decisions/adr/ADR-001.md", &adr);
    write_file(&project, "decisions/bdr/BDR-001.md", &bdr);
    let configuration = config_text(&project);

    for arguments in [
        &["adr", "list"][..],
        &["adr", "list", "--json"][..],
        &["bdr", "list"][..],
        &["bdr", "list", "--json"][..],
    ] {
        assert_success(&run(&project, arguments));
    }

    assert_eq!(
        fs::read(project.path().join("decisions/adr/ADR-001.md")).expect("the record reads"),
        adr.as_bytes()
    );
    assert_eq!(
        fs::read(project.path().join("decisions/bdr/BDR-001.md")).expect("the record reads"),
        bdr.as_bytes()
    );
    assert_eq!(config_text(&project), configuration);
    assert_eq!(entry_names(&project, "decisions/adr"), ["ADR-001.md"]);
    assert_eq!(entry_names(&project, "decisions/bdr"), ["BDR-001.md"]);
}
