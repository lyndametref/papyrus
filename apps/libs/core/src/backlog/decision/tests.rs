use crate::backlog::record::RecordError;
use crate::test_support::{TestDir, assert_json, seed_config, write_text};

use super::{Decision, OutputFormat};

const FULL_DECISION: &str = include_str!("../../../../../test-fixtures/decision/full-decision.md");

fn full_decision() -> Decision {
    Decision::parse(FULL_DECISION, "adr").expect("decision fixture parses")
}

fn superseded_text() -> String {
    FULL_DECISION
        .replace("status: proposed", "status: superseded")
        .replace("superseded_by: null", "superseded_by: ADR-002")
}

fn superseded_decision() -> Decision {
    Decision::parse(&superseded_text(), "adr").expect("superseded decision parses")
}

fn one_type_config() -> crate::model::Config {
    let mut config = seed_config();
    config.decision_types.shift_remove("bdr");
    config
}

#[test]
fn should_parse_the_decision_metadata_and_nygard_sections() {
    let decision = full_decision();
    assert_eq!(decision.id, "ADR-001");
    assert_eq!(decision.title, "Adopt one console format");
    assert_eq!(decision.decision_type, "adr");
    assert_eq!(decision.status.as_deref(), Some("proposed"));
    assert_eq!(
        decision.decision.as_deref(),
        Some("Use Markdown for every decision record.")
    );
    assert_eq!(
        decision.context.as_deref(),
        Some("A contributor reads the reasoning behind a project decision.")
    );
    assert_eq!(
        decision.consequences.as_deref(),
        Some(
            "- One parser serves every record category.\n\
             - One renderer keeps the console readable."
        )
    );
    assert_eq!(decision.superseded_by, None);
    assert_eq!(decision.labels, ["architecture", "console"]);
    assert_eq!(decision.references, ["REQ-004.003", "TECH-032"]);
    assert_eq!(
        decision.created_date.as_deref(),
        Some("2026-12-01T10:00:00Z")
    );
    assert_eq!(
        decision.updated_date.as_deref(),
        Some("2026-12-02T11:30:00Z")
    );
}

#[test]
fn should_leave_an_absent_section_empty() {
    let text = "---\nid: ADR-001\ntitle: T\n---\n# T\n";
    let decision = Decision::parse(text, "adr").expect("minimal decision parses");
    assert_eq!(decision.decision, None);
    assert_eq!(decision.context, None);
    assert_eq!(decision.consequences, None);
}

#[test]
fn should_load_a_decision_from_the_root_when_one_type_is_configured() {
    let dir = TestDir::new();
    write_text(&dir, "decisions/ADR-001.md", FULL_DECISION);
    let decision = Decision::load(dir.path(), &one_type_config(), "adr", "ADR-001")
        .expect("active decision loads");
    assert_eq!(decision.id, "ADR-001");
    assert_eq!(decision.decision_type, "adr");
}

#[test]
fn should_load_an_archived_decision_and_keep_its_stored_status() {
    let dir = TestDir::new();
    let text = FULL_DECISION.replace("status: proposed", "status: rejected");
    write_text(&dir, "decisions/archive/ADR-001.md", &text);
    let decision = Decision::load(dir.path(), &one_type_config(), "adr", "ADR-001")
        .expect("archived decision loads");
    assert_eq!(decision.status.as_deref(), Some("rejected"));
}

#[test]
fn should_load_decisions_from_typed_directories_when_several_types_are_configured() {
    let dir = TestDir::new();
    write_text(&dir, "decisions/adr/ADR-001.md", FULL_DECISION);
    write_text(
        &dir,
        "decisions/bdr/BDR-001.md",
        &FULL_DECISION.replace("ADR-001", "BDR-001"),
    );
    let config = seed_config();
    let adr = Decision::load(dir.path(), &config, "adr", "ADR-001").expect("adr loads");
    let bdr = Decision::load(dir.path(), &config, "bdr", "BDR-001").expect("bdr loads");
    assert_eq!(adr.decision_type, "adr");
    assert_eq!(bdr.decision_type, "bdr");
}

#[test]
fn should_load_an_archived_decision_from_its_type_archive_when_several_types_are_configured() {
    let dir = TestDir::new();
    let text = FULL_DECISION.replace("status: proposed", "status: deprecated");
    write_text(&dir, "decisions/adr/archive/ADR-001.md", &text);
    let decision = Decision::load(dir.path(), &seed_config(), "adr", "ADR-001")
        .expect("archived decision loads from its type archive");
    assert_eq!(decision.decision_type, "adr");
    assert_eq!(decision.status.as_deref(), Some("deprecated"));
}

#[test]
fn should_report_not_found_for_an_absent_decision() {
    let dir = TestDir::new();
    let error = Decision::load(dir.path(), &one_type_config(), "adr", "ADR-404")
        .expect_err("absent decision is not found");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "ADR-404"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn should_report_not_found_when_the_prefix_names_no_configured_type() {
    let dir = TestDir::new();
    write_text(&dir, "decisions/UNK-001.md", FULL_DECISION);
    let error = Decision::load(dir.path(), &one_type_config(), "adr", "UNK-001")
        .expect_err("unconfigured prefix is not found");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "UNK-001"));
}

#[test]
fn should_report_not_found_when_the_prefix_names_another_type() {
    let dir = TestDir::new();
    write_text(&dir, "decisions/bdr/BDR-001.md", FULL_DECISION);
    let error = Decision::load(dir.path(), &seed_config(), "adr", "BDR-001")
        .expect_err("another type is not found through the adr family");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "BDR-001"));
}

#[test]
fn should_render_every_field_as_plain_text() {
    let rendered = full_decision()
        .render(OutputFormat::PlainText)
        .expect("plain text renders");
    assert_eq!(
        rendered,
        "ADR-001: Adopt one console format
Type: adr
Status: proposed
Decision:
Use Markdown for every decision record.
Context:
A contributor reads the reasoning behind a project decision.
Consequences:
- One parser serves every record category.
- One renderer keeps the console readable.
Labels: architecture, console
References: REQ-004.003, TECH-032
Created: 2026-12-01T10:00:00Z
Updated: 2026-12-02T11:30:00Z"
    );
}

#[test]
fn should_name_the_successor_of_a_superseded_decision_in_plain_text() {
    let rendered = superseded_decision()
        .render(OutputFormat::PlainText)
        .expect("plain text renders");
    assert!(
        rendered.contains("Status: superseded\nSuperseded by: ADR-002\n"),
        "{rendered}"
    );
}

#[test]
fn should_render_the_decision_as_json_values() {
    assert_json(
        full_decision().render(OutputFormat::Json),
        serde_json::json!({
            "id": "ADR-001",
            "title": "Adopt one console format",
            "type": "adr",
            "status": "proposed",
            "decision": "Use Markdown for every decision record.",
            "context": "A contributor reads the reasoning behind a project decision.",
            "consequences": "- One parser serves every record category.\n- One renderer keeps the console readable.",
            "superseded_by": null,
            "labels": ["architecture", "console"],
            "references": ["REQ-004.003", "TECH-032"],
            "created_date": "2026-12-01T10:00:00Z",
            "updated_date": "2026-12-02T11:30:00Z"
        }),
    );
}

#[test]
fn should_render_the_successor_as_a_json_value() {
    let rendered = superseded_decision()
        .render(OutputFormat::Json)
        .expect("json renders");
    let value: serde_json::Value = serde_json::from_str(&rendered).expect("output is json");
    assert_eq!(value["superseded_by"], "ADR-002");
}

fn decision_markdown(id: &str, status: &str) -> String {
    FULL_DECISION
        .replace("ADR-001", id)
        .replace("status: proposed", &format!("status: {status}"))
}

#[test]
fn should_list_only_the_active_decisions_of_the_requested_type() {
    let dir = TestDir::new();
    write_text(
        &dir,
        "decisions/adr/ADR-001.md",
        &decision_markdown("ADR-001", "proposed"),
    );
    write_text(
        &dir,
        "decisions/adr/ADR-002.md",
        &decision_markdown("ADR-002", "accepted"),
    );
    write_text(
        &dir,
        "decisions/adr/archive/ADR-003.md",
        &decision_markdown("ADR-003", "rejected"),
    );
    write_text(
        &dir,
        "decisions/bdr/BDR-001.md",
        &decision_markdown("BDR-001", "proposed"),
    );

    let decisions = Decision::list(dir.path(), &seed_config(), "adr").expect("adr decisions list");
    let ids = decisions
        .iter()
        .map(|decision| decision.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["ADR-001", "ADR-002"]);
}

#[test]
fn should_reject_a_listed_record_whose_prefix_names_another_type() {
    let dir = TestDir::new();
    write_text(
        &dir,
        "decisions/adr/BDR-001.md",
        &decision_markdown("BDR-001", "proposed"),
    );

    let error = Decision::list(dir.path(), &seed_config(), "adr").expect_err("bdr is not adr");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "BDR-001"));
}

#[test]
fn should_list_root_decisions_when_one_type_is_configured() {
    let dir = TestDir::new();
    write_text(&dir, "decisions/ADR-001.md", FULL_DECISION);
    write_text(
        &dir,
        "decisions/archive/ADR-002.md",
        &decision_markdown("ADR-002", "rejected"),
    );

    let decisions =
        Decision::list(dir.path(), &one_type_config(), "adr").expect("adr decisions list");
    let ids = decisions
        .iter()
        .map(|decision| decision.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["ADR-001"]);
}

#[test]
fn should_render_a_decision_list_row_with_its_type_status_labels_and_dates() {
    let rendered = Decision::render_list(&[full_decision()], OutputFormat::PlainText)
        .expect("plain text list renders");
    assert_eq!(
        rendered,
        "ADR-001: Adopt one console format [architecture, console] \
         | Type: adr | Status: proposed \
         | Created: 2026-12-01T10:00:00Z | Updated: 2026-12-02T11:30:00Z"
    );
}

#[test]
fn should_emit_decision_list_rows_as_json_values() {
    assert_json(
        Decision::render_list(&[full_decision()], OutputFormat::Json),
        serde_json::json!([{
            "id": "ADR-001",
            "title": "Adopt one console format",
            "labels": ["architecture", "console"],
            "type": "adr",
            "status": "proposed",
            "created_date": "2026-12-01T10:00:00Z",
            "updated_date": "2026-12-02T11:30:00Z"
        }]),
    );
}

#[test]
fn should_render_an_empty_decision_list() {
    assert_eq!(
        Decision::render_list(&[], OutputFormat::PlainText).expect("plain text list renders"),
        ""
    );
    assert_json(
        Decision::render_list(&[], OutputFormat::Json),
        serde_json::json!([]),
    );
}
