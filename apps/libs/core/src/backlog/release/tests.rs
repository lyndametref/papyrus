use crate::test_support::{TestDir, demo_config, write_text};

use super::{OutputFormat, Release};

const FULL_RELEASE: &str = include_str!("../../../../../test-fixtures/release/full-release.md");

fn parsed() -> Release {
    Release::parse(FULL_RELEASE).expect("full release fixture parses")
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
fn should_load_a_release_with_its_folder_prefix_and_parser_wiring() {
    let dir = TestDir::new();
    write_text(&dir, "backlog/releases/REL-001.md", FULL_RELEASE);

    let release =
        Release::load(dir.path(), &demo_config(), "REL-001").expect("active release loads");

    assert_eq!(release.id, "REL-001");
    assert_eq!(release.title, "Full release");
    assert_eq!(release.status.as_deref(), Some("planned"));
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
