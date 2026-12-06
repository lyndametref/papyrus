---
id: TASK-020
title: "List document records in the console"
created_date: '2026-12-06T11:25:44Z'
updated_date: '2026-12-06T12:52:29Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-005.001
  - REQ-005.007
  - REQ-005.008
  - REQ-007.002
  - REQ-007.004
  - TECH-004
  - TECH-033
  - TECH-031
  - NFR-004.005
  - TC-059
  - TC-135
  - TC-064
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-018
  - TASK-019
ordinal: 3
documentation: []
type: null
---

## Description
# List document records in the console

## Goal

A project contributor can list the records of any configured document type in the console and scan each record by identifier, title, and labels, with no reference list and no archived records.

## Product context

The console list is the discovery surface for document types. REQ-005.017 fixes what a row contains for each document model and how a `grouped-record` list merges its group and member rows. After this task, a contributor can find a record and then open it with the console view.

## Scope

- Add `papyrus <slug> list` for every configured document type.
- Render one line per record with the identifier, the title, and the labels when the model carries them.
- Render a `formatted-record` row with the identifier and title only, with no labels.
- Render a `grouped-record` list by merging its group records and their members in group order, then member order within each group; each group row is followed by only its own members and member rows are read-only.
- Exclude every archived record.
- Emit row values under the global `--json` option without console formatting.
- Leave a type that is not configured without a command or list output.

## Out of scope

- Creating, editing, archiving, deleting, or adopting a record.
- The single-record views, which are separate tasks.
- Browser lists and grouped collapsing.
- Filters, limit, sort, watch, and readiness.
- Any stored schema change or write to a record or configuration file.

## Requirements

- A console list shows one line per record with the identifier, the title, and the labels when the record model carries them; a `formatted-record` row carries the identifier and title only (REQ-005.017).
- No list carries a reference list (REQ-005.017).
- A `grouped-record` list shows group records and their members merged in group order, then member order within each group, with member rows read-only (REQ-005.001, REQ-005.017).
- Archived records appear in no list (REQ-005.007).
- Plain text is the default output and `--json` carries the row values without console formatting (TECH-033 shared rules).
- A document type exists only when the configuration declares it (REQ-007.002).

## Technical specification

- TECH-033 shared rules require one line per record, a row that begins with the identifier and title, plain text by default, JSON values without console formatting, and no archived records.
- TECH-033 Document lists defines the identifier, title, and labels row, the merged grouped-record sequence, and that console lists do not render declared slots.
- TECH-031 General Keys and Document Keys identify the stored labels and the field projection the row reads.
- TECH-004 Record Layout places active records in the type directory and archived records in its `archive/` subfolder.
- TECH-033 does not define console slots; slots are a browser column.
- Exit codes follow REQ-001.004: a usage error is 2 and a missing record is 3.

## Test cases

- TC-059: the CLI list shows only the identifier, title, and labels for a config-defined document type, with no references, while the CLI view keeps the references.
- TC-135: a bundle list prints BND-001, its members in member order, BND-002, then its member, with each group row followed by only its own members.
- TC-064: list rendering leaves every record file and the configuration unchanged.
- No dedicated test case exists for a formatted-record console list row; REQ-005.017 and TECH-033 Document lists specify it.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: the document list command, the document record inventory, and the grouped merge.
- UI: console list rows in plain text and JSON, with no reference list.
- Tests: integration tests for TC-059, TC-135, and TC-064 plus unit tests for formatted-row content and archived exclusion.
- Other affected surface: command dispatch and help for configured document slugs.

## Prefactoring

Reuses the read model delivered by TASK-018 and the formatted-record read model delivered by TASK-019.

## Blocked by

- TASK-018 — View a Markdown document record in the console
- TASK-019 — View a formatted record in the console

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: document list integration tests covering TC-059, TC-135, and TC-064
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: list a simple-record type, a grouped-record type, and a formatted-record type, with an archived record present, and repeat with `--json`

## Acceptance Criteria
- [ ] papyrus <slug> list prints one line per record with the identifier, the title, and the labels when the record model carries them; a formatted-record row carries the identifier and title only.
- [ ] No list row carries a reference list.
- [ ] A grouped-record list shows group records and their members merged in group order, then member order within each group, with each group row followed by only its own members and member rows read-only.
- [ ] Archived records appear in no list.
- [ ] --json carries the row values with no console formatting.
- [ ] A type that is not configured has no list command and produces no list output.
- [ ] Listing records writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
