---
id: TASK-028
title: "Consolidate shared backlog loader tests"
created_date: '2026-12-06T17:02:29Z'
updated_date: '2026-12-06T18:48:15Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.001
  - REQ-002.002
  - REQ-002.005
  - REQ-002.006
  - NFR-004.002
  - TECH-003
  - TECH-004
  - TECH-012
  - TECH-033
  - TC-015
  - TC-016
  - TC-017
  - TC-019
  - TC-021
  - TC-022
  - TC-050
status: Done
assignee: []
milestone: MS-006
dependencies:
  - TASK-027
ordinal: 2
documentation: []
type: null
---

## Description
# Consolidate shared backlog loader tests

## Goal

The four shared backlog-loading behaviors are covered once on the shared loader, and each record type keeps only one successful-load test for its folder, prefix, and parser wiring.

## Product context

Task, milestone, and release currently repeat four identical loader tests with duplicated temporary-project setup. Consolidation removes the duplication while preserving proof that each type still finds its own records and reports failures correctly.

## Scope

- Cover active-directory loading, archive fallback, missing-record reporting, and invalid-identifier rejection on the shared backlog loader.
- Retain one successful load per record type to check folder, prefix, and parser wiring.
- Remove the repeated per-type copies of the four shared scenarios and their duplicated setup.
- Preserve the observable outcomes: status and identifier retention on archive, exit code 3 for an unknown or invalid identifier, and the existing CLI exit-4 control-character checks unchanged.

## Out of scope

- Changing the loader implementation or the on-disk record layout.
- Changing archive, restore, delete, or identifier-allocation behavior.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-002.001, REQ-002.005, REQ-002.006: tasks, milestones and releases keep their documented attributes and commands.
- REQ-002.002: a view shows a record; an unknown record is not viewable.
- NFR-004.002: no operation reads or writes outside the project directory.

## Technical specification

- TECH-004 Record Layout: a backlog record lives in its type folder and an archived record in that folder's archive/ subfolder.
- TECH-003 Record Identifiers: prefix, padding, and single identifier space; an identifier never changes across lifecycle states.
- TECH-012 Archive command: the file move is the state change, archiving changes no status, and archived records are hidden from lists but viewable.
- TECH-033 Record Lists: archived records appear in no list.

## Test cases

- TC-015, TC-016, TC-017: milestone archive moves open and closed records to archive and keeps status; archiving an archived record is a no-op success.
- TC-019: milestone archive of an unknown ID exits 3 and writes nothing.
- TC-021, TC-022: archived milestones are hidden from lists and remain viewable but not editable.
- TC-050: an identifier containing an embedded newline is rejected with exit code 4 and changes no record.

## Vertical slice

- Schema: N/A — no stored format changes.
- API: N/A — loader interfaces keep their behavior.
- UI: N/A — no console or browser presentation changes.
- Tests: shared loader test group plus three retained per-type wiring tests; removal of the duplicated cases.
- Other affected surface: temporary-project setup helpers shared by the tests.

## Prefactoring

TASK-027 — the shared front-matter definition is the parser wiring that the retained successful-load test must verify.

## Blocked by

- TASK-027 — Share common backlog front matter and remove the task body re-export module

## Verification evidence

- Build: cargo build --workspace --locked from apps/.
- Automated tests: cargo test --workspace --locked -p papyrus-core from apps/.
- Integration or end-to-end tests: active, archived, missing, and invalid-identifier loads for each backlog type.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: confirm no per-type copy of the four shared scenarios remains.

## Acceptance Criteria
- [ ] The shared backlog loader has one test group covering load from the active directory, fallback to the archive, reporting a missing record, and rejecting an invalid identifier.
- [ ] A task, milestone or release stored in an archive folder loads with its original status and identifier, and an unknown identifier fails with exit code 3 without writing or moving a file (TC-015, TC-016, TC-017, TC-019).
- [ ] One successful load remains per record type and verifies that type's folder, prefix and parser wiring; archived milestones stay hidden from lists but remain viewable (TC-021, TC-022).
- [ ] The twelve duplicated per-type loader tests are replaced by the shared scenarios plus the three retained wiring tests, with no loss of behavioral coverage.
- [ ] The TECH-003, TECH-004, TECH-012 and TECH-033 sections describing identifiers, record layout, archive lifecycle and hidden archived records still match the implemented code after the change; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
