//! Tests for unsetting one scalar or collection configuration key.

use std::fs;

use crate::test_support::{TestDir, write_config};

use super::test_support::{PRESERVED, WIDGET, assert_validation};
use super::{LoadMode, load};

const WIDGET_RECORD_NAME: &str =
    "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    record_name: Term\n";
const WIDGET_STATUSES: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    statuses:\n      - name: Review\n        verb: review\n      - name: Draft\n        verb: draft\n";
const TASK_STATUSES: &str =
    "statuses:\n  - name: Review\n    verb: review\n  - name: Draft\n    verb: draft\n";
const WIDGET_SLOTS: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    slots:\n      - term\n      - status\n";

#[test]
fn should_remove_a_scalar_key_and_restore_its_default() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET_RECORD_NAME);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let outcome = loaded
        .unset(dir.path(), &path, "document_types.widget.record_name")
        .expect("scalar unset succeeds");
    assert_eq!(outcome.line(), "document_types.widget.record_name: Widget");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert_eq!(
        reloaded
            .get_text("document_types.widget.record_name")
            .expect("record_name default resolves"),
        "Widget"
    );
    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(!text.contains("record_name"), "text: {text}");
}

#[test]
fn should_remove_a_document_type_statuses_list_and_restore_no_custom_statuses() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET_STATUSES);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .unset(dir.path(), &path, "document_types.widget.statuses")
        .expect("statuses unset succeeds");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert!(
        reloaded.effective().document_types["widget"]
            .statuses
            .is_none()
    );
    assert!(
        !reloaded
            .list_lines()
            .iter()
            .any(|line| line.contains("document_types.widget.statuses")),
        "lines: {:#?}",
        reloaded.list_lines()
    );
    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(!text.contains("statuses:"), "text: {text}");
}

#[test]
fn should_remove_the_task_statuses_list_and_restore_the_builtin_pairs() {
    let dir = TestDir::new();
    let path = write_config(&dir, TASK_STATUSES);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .unset(dir.path(), &path, "statuses")
        .expect("task statuses unset succeeds");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    let names: Vec<_> = reloaded
        .effective()
        .statuses
        .iter()
        .map(|pair| pair.name.as_str())
        .collect();
    assert_eq!(names, ["ToDo", "In-Progress", "Done"]);
    assert!(
        reloaded
            .list_lines()
            .iter()
            .any(|line| line == "statuses[0].name: ToDo"),
        "lines: {:#?}",
        reloaded.list_lines()
    );
    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(!text.contains("Review"), "text: {text}");
}

#[test]
fn should_remove_the_slots_list_and_restore_the_empty_default() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET_SLOTS);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .unset(dir.path(), &path, "document_types.widget.slots")
        .expect("slots unset succeeds");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert!(
        reloaded.effective().document_types["widget"]
            .slots
            .is_empty()
    );
    assert!(
        !reloaded
            .list_lines()
            .iter()
            .any(|line| line.contains("document_types.widget.slots")),
        "lines: {:#?}",
        reloaded.list_lines()
    );
    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(!text.contains("slots:"), "text: {text}");
}

#[test]
fn should_preserve_unknown_and_untouched_attributes_when_unsetting() {
    let dir = TestDir::new();
    let path = write_config(&dir, PRESERVED);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .unset(dir.path(), &path, "document_types.widget.record_name")
        .expect("scalar unset succeeds");

    let text = fs::read_to_string(&path).expect("configuration reads");
    for expected in [
        "unknown_top: 1",
        "template: x",
        "prefix: FMT",
        "directory: formats/",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }
    assert!(!text.contains("record_name"), "text: {text}");
}

#[test]
fn should_refuse_an_invalid_result_and_leave_the_file_unchanged() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .unset(dir.path(), &path, "document_types.widget.prefix")
        .expect_err("removing a required prefix is refused");
    let diagnostics = assert_validation(error);
    assert!(
        diagnostics[0].contains("prefix"),
        "diagnostics: {diagnostics:?}"
    );
    assert_eq!(fs::read(&path).expect("configuration reads"), before);
}

#[test]
fn should_reject_an_unresolvable_selector_without_writing() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    for selector in [
        "document_types.widget.unknown",
        "document_types.missing.statuses",
    ] {
        let error = loaded
            .unset(dir.path(), &path, selector)
            .expect_err("selector does not resolve");
        assert_validation(error);
        assert_eq!(fs::read(&path).expect("configuration reads"), before);
    }
}
