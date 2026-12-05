//! Tests for relocating a configured folder during a set.

use std::fs;
use std::path::{Path, PathBuf};

use crate::test_support::TestDir;

use super::relocate::{FolderKey, relocate};

fn write_file(dir: &TestDir, relative: &str, contents: &str) -> PathBuf {
    let path = dir.path().join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("folder is created");
    }
    fs::write(&path, contents).expect("file is written");
    path
}

fn read_file(dir: &TestDir, relative: &str) -> String {
    fs::read_to_string(dir.path().join(relative)).expect("file reads")
}

#[test]
fn should_map_the_four_folder_keys_to_their_project_paths() {
    let config = crate::test_support::seed_config();
    let root = Path::new("/project");
    let cases = [
        ("backlog_directory", root.join(&config.backlog_directory)),
        ("decision_directory", root.join(&config.decision_directory)),
        ("doc_directory", root.join(&config.doc_directory)),
    ];
    for (selector, expected) in cases {
        let key = FolderKey::parse(selector).expect("selector is a folder key");
        let (source, destination) = key
            .pair(&config, &config, root)
            .expect("folder path resolves");
        assert_eq!(source, expected);
        assert_eq!(destination, expected);
    }

    let slug = config
        .document_types
        .keys()
        .next()
        .expect("Seed declares a document type");
    let selector = format!("document_types.{slug}.directory");
    let key = FolderKey::parse(&selector).expect("selector is a folder key");
    let expected = root
        .join(&config.doc_directory)
        .join(&config.document_types[slug].directory);
    let (source, destination) = key
        .pair(&config, &config, root)
        .expect("folder path resolves");
    assert_eq!(source, expected);
    assert_eq!(destination, expected);
}

#[test]
fn should_ignore_a_scalar_selector_and_a_decision_type_directory() {
    assert!(FolderKey::parse("document_types.widget.prefix").is_none());
    assert!(FolderKey::parse("decision_types.adr.directory").is_none());
}

#[test]
fn should_move_every_file_and_subfolder_to_the_new_folder() {
    let dir = TestDir::new();
    write_file(&dir, "widgets/WGT-001.md", "record");
    write_file(&dir, "widgets/notes/readme.md", "note");

    let report = relocate(
        dir.path(),
        "document_types.widget.directory",
        &dir.path().join("widgets"),
        &dir.path().join("drafts"),
    )
    .expect("relocation succeeds");

    assert!(!report.non_atomic);
    assert_eq!(read_file(&dir, "drafts/WGT-001.md"), "record");
    assert_eq!(read_file(&dir, "drafts/notes/readme.md"), "note");
    assert!(!dir.path().join("widgets").exists());
}

#[test]
fn should_merge_into_an_existing_destination_when_no_relative_path_conflicts() {
    let dir = TestDir::new();
    write_file(&dir, "widgets/WGT-001.md", "record");
    write_file(&dir, "drafts/notes/readme.md", "existing");

    relocate(
        dir.path(),
        "document_types.widget.directory",
        &dir.path().join("widgets"),
        &dir.path().join("drafts"),
    )
    .expect("relocation succeeds");

    assert_eq!(read_file(&dir, "drafts/WGT-001.md"), "record");
    assert_eq!(read_file(&dir, "drafts/notes/readme.md"), "existing");
    assert!(!dir.path().join("widgets").exists());
}

#[test]
fn should_report_a_conflict_and_leave_both_folders_unchanged() {
    let dir = TestDir::new();
    let source = write_file(&dir, "widgets/notes", "source");
    let destination = write_file(&dir, "drafts/notes", "destination");

    let error = relocate(
        dir.path(),
        "document_types.widget.directory",
        &dir.path().join("widgets"),
        &dir.path().join("drafts"),
    )
    .expect_err("a repeated relative path is a conflict");

    let crate::config::ConfigError::Validation(diagnostics) = error else {
        panic!("expected a validation outcome, got {error:?}");
    };
    assert!(
        diagnostics[0].contains("conflict"),
        "diagnostics: {diagnostics:?}"
    );
    assert_eq!(fs::read_to_string(&source).expect("source reads"), "source");
    assert_eq!(
        fs::read_to_string(&destination).expect("destination reads"),
        "destination"
    );
}

#[test]
fn should_reject_a_folder_path_that_resolves_outside_the_project() {
    let dir = TestDir::new();
    let outside = TestDir::new();
    write_file(&dir, "widgets/WGT-001.md", "record");
    std::os::unix::fs::symlink(outside.path(), dir.path().join("drafts"))
        .expect("destination symlink is created");

    let error = relocate(
        dir.path(),
        "document_types.widget.directory",
        &dir.path().join("widgets"),
        &dir.path().join("drafts"),
    )
    .expect_err("an escaping destination is rejected");

    let crate::config::ConfigError::Validation(diagnostics) = error else {
        panic!("expected a validation outcome, got {error:?}");
    };
    assert!(
        diagnostics[0].contains("outside the project"),
        "diagnostics: {diagnostics:?}"
    );
    assert!(dir.path().join("widgets/WGT-001.md").is_file());
}
