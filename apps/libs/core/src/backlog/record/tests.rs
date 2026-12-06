//! Tests for the shared loader used by every backlog record type.

use crate::backlog::record::{RecordError, load_record};
use crate::model::Config;
use crate::test_support::{TestDir, demo_config, write_text};

const RECORD: &str = "---\nid: TEST-001\ntitle: Shared record\nstatus: open\n---\n";
const FOLDER: &str = "records";
const PREFIX: &str = "TEST";
const KIND: &str = "test record";

/// Loads one record through the shared loader with a pass-through parser.
fn load(dir: &TestDir, config: &Config, id: &str) -> Result<String, RecordError> {
    load_record(dir.path(), config, FOLDER, PREFIX, KIND, id, |text| {
        Ok(text.to_owned())
    })
}

#[test]
fn should_load_a_record_from_the_active_folder() {
    let dir = TestDir::new();
    write_text(&dir, "backlog/records/TEST-001.md", RECORD);

    let loaded = load(&dir, &demo_config(), "TEST-001").expect("active record loads");

    assert!(loaded.contains("id: TEST-001"), "{loaded}");
    assert!(loaded.contains("status: open"), "{loaded}");
}

#[test]
fn should_fall_back_to_the_archive_when_no_active_record_exists() {
    let dir = TestDir::new();
    write_text(&dir, "backlog/records/archive/TEST-001.md", RECORD);

    let loaded = load(&dir, &demo_config(), "TEST-001").expect("archived record loads");

    assert!(loaded.contains("id: TEST-001"), "{loaded}");
    assert!(loaded.contains("status: open"), "{loaded}");
}

#[test]
fn should_report_a_missing_record_with_exit_code_three() {
    let dir = TestDir::new();

    let error = load(&dir, &demo_config(), "TEST-404").expect_err("absent record");

    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "TEST-404"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn should_reject_an_identifier_that_is_not_a_record_identifier() {
    let dir = TestDir::new();
    // The folder must exist so an unguarded traversal would resolve to the outside file.
    write_text(&dir, "backlog/records/TEST-001.md", RECORD);
    write_text(&dir, "backlog/ESCAPE.md", RECORD);

    let error = load(&dir, &demo_config(), "../ESCAPE").expect_err("invalid identifier");

    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "../ESCAPE"));
}

#[test]
fn should_load_from_the_configured_backlog_directory() {
    let dir = TestDir::new();
    write_text(&dir, "work/records/TEST-001.md", RECORD);
    let mut config = demo_config();
    config.backlog_directory = "work/".to_owned();

    let loaded = load(&dir, &config, "TEST-001").expect("configured record loads");

    assert!(loaded.contains("id: TEST-001"), "{loaded}");
}
