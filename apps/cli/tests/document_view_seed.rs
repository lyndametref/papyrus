//! Integration test for viewing a Seed-defined simple-record document.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use common::{assert_contains_all, assert_success, initialized, run, stdout, write_file};

#[test]
fn should_view_a_seed_simple_record_with_its_declared_field_sections() {
    let project = initialized();
    let record = "\
---
id: REQ-001
title: A requirement
status: active
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-01T10:00:00Z'
---

## User Story

As a user.

## Description

A description.

## Acceptance Criteria

- #1 first
- #2 second
";
    write_file(&project, "docs/requirements/business/REQ-001.md", record);
    let output = run(&project, &["req", "view", "REQ-001"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(
        &text,
        &[
            "REQ-001: A requirement",
            "User Story:",
            "As a user.",
            "Description:",
            "A description.",
            "Acceptance Criteria:",
            "first",
            "second",
        ],
    );
    assert!(!text.contains("Open Questions"), "{text}");
    assert!(!text.contains("- #1"), "{text}");
}
