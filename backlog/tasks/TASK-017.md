---
id: TASK-017
title: "List releases"
created_date: '2026-12-05T20:43:10Z'
updated_date: '2026-12-05T23:19:57Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-002.006
  - TECH-033
  - TC-250
  - TC-251
  - TECH-002
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-013
ordinal: 7
documentation: []
type: null
---

## Description
# List releases

## Goal

A contributor can list releases in plain text or JSON without opening each record.

## Product context

REQ-002.002 defines the release list as the delivery-level discovery surface. Releases have no filters of their own, so the list shows every non-archived release.

## Scope

- Add `release list` with plain-text rows and JSON output under the global `--json` option.
- Render one row per release containing the identifier, title, and labels, with no dates.
- Exclude archived releases.
- Accept no filter beyond the global options.

## Out of scope

- Release views.
- Milestone and task lists.
- Creating, closing, replanning, archiving, or deleting releases.
- Any write or schema change.

## Requirements

- `papyrus release list` prints releases as plain text or JSON and accepts no filter beyond the global options (REQ-002.002).
- Release list rows do not show created or updated dates (REQ-002.002).
- Archived releases appear in no list (REQ-002.006, TECH-033 shared rules).

## Technical specification

- TECH-033 Milestone and release lists defines the release row content, plain text and JSON, and the absence of a filter beyond global options.
- TECH-033 shared rules require one line per record, identifier and title first, JSON values without console formatting, and no archived records.
- TECH-010 Release defines the stored title, labels, and references attributes.
- Exit codes follow REQ-001.004: an invalid extra option is a usage error (2).

## Test cases

- TC-251: `release list` and `release list --json` succeed and honour plain text and JSON, while `release list --status planned` is rejected as a usage error with exit code 2.
- TC-250: release rows show neither the created nor the updated date.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: `release list` command and plain-text/JSON row rendering.
- UI: console release rows.
- Tests: integration tests for TC-251 and TC-250.
- Other affected surface: command help for `release list`.

## Prefactoring

The list renderer delivered by TASK-013 is reused.

## Blocked by

- TASK-013 — List tasks with filters, limit, and sort

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: release list integration tests covering TC-251 and TC-250
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: list releases in plain text and JSON, confirm an archived release is absent, and confirm an extra filter is rejected

## Acceptance Criteria
- [ ] papyrus release list prints one line per release in plain text by default and the same releases in machine-readable form under --json.
- [ ] Each release-list row shows the identifier, the title, and the labels, and shows no created or updated date.
- [ ] Archived releases appear in no release list row.
- [ ] The release list accepts no filter beyond the global options, and a release list command with an extra filter such as --status planned is rejected as a usage error with exit code 2.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
