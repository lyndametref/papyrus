use std::fs;

use crate::backlog::record::RecordError;
use crate::test_support::{TestDir, demo_config};

use super::{OutputFormat, Release};

const FULL_RELEASE: &str = include_str!("../../../../../test-fixtures/release/full-release.md");

fn parsed() -> Release {
    Release::parse(FULL_RELEASE).expect("full release fixture parses")
}

fn write_release(dir: &TestDir, relative: &str) {
    let path = dir.path().join(relative);
    fs::create_dir_all(path.parent().expect("release folder has a parent"))
        .expect("release folder is created");
    fs::write(path, FULL_RELEASE).expect("release fixture is written");
}

#[test]
fn should_parse_the_release_metadata() {
    let release = parsed();
    assert_eq!(release.id, "REL-001");
    assert_eq!(release.title, "Full release");
    assert_eq!(release.status.as_deref(), Some("planned"));
    assert_eq!(release.description.as_deref(), Some("A described release."));
    assert_eq!(release.labels, ["alpha", "beta"]);
    assert_eq!(release.references, ["REQ-002.002", "TECH-032"]);
    assert_eq!(
        release.created_date.as_deref(),
        Some("2026-12-01T10:00:00Z")
    );
    assert_eq!(
        release.updated_date.as_deref(),
        Some("2026-12-02T11:30:00Z")
    );
}

#[test]
fn should_load_a_release_from_the_active_folder() {
    let dir = TestDir::new();
    write_release(&dir, "backlog/releases/REL-001.md");
    let release =
        Release::load(dir.path(), &demo_config(), "REL-001").expect("active release loads");
    assert_eq!(release.id, "REL-001");
}

#[test]
fn should_load_an_archived_release_when_no_active_release_exists() {
    let dir = TestDir::new();
    write_release(&dir, "backlog/releases/archive/REL-001.md");
    let release =
        Release::load(dir.path(), &demo_config(), "REL-001").expect("archived release loads");
    assert_eq!(release.id, "REL-001");
}

#[test]
fn should_report_not_found_for_an_absent_release() {
    let dir = TestDir::new();
    let error = Release::load(dir.path(), &demo_config(), "REL-404").expect_err("absent release");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "REL-404"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn should_not_load_a_path_that_is_not_a_release_identifier() {
    let dir = TestDir::new();
    fs::write(dir.path().join("ESCAPE.md"), FULL_RELEASE).expect("outside file is written");
    let error =
        Release::load(dir.path(), &demo_config(), "../ESCAPE").expect_err("not an identifier");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "../ESCAPE"));
}

#[test]
fn should_render_the_full_release_as_plain_text() {
    let rendered = parsed()
        .render(OutputFormat::PlainText)
        .expect("plain text renders");
    assert_eq!(
        rendered,
        "REL-001: Full release
Status: planned
Description:
A described release.
Labels: alpha, beta
References: REQ-002.002, TECH-032
Created: 2026-12-01T10:00:00Z
Updated: 2026-12-02T11:30:00Z"
    );
}

#[test]
fn should_render_the_full_release_as_json_values() {
    let rendered = parsed().render(OutputFormat::Json).expect("json renders");
    let value: serde_json::Value = serde_json::from_str(&rendered).expect("output is json");
    assert_eq!(
        value,
        serde_json::json!({
            "id": "REL-001",
            "title": "Full release",
            "status": "planned",
            "description": "A described release.",
            "labels": ["alpha", "beta"],
            "references": ["REQ-002.002", "TECH-032"],
            "created_date": "2026-12-01T10:00:00Z",
            "updated_date": "2026-12-02T11:30:00Z"
        })
    );
}
