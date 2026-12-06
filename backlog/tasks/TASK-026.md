---
id: TASK-026
title: "List the decisions of a configured type in the console"
created_date: '2026-12-06T13:04:48Z'
updated_date: '2026-12-06T16:16:03Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-004.003
  - REQ-004.001
  - REQ-005.010
  - REQ-001.004
  - TECH-002
  - TECH-004
  - TECH-006
  - TECH-009
  - TECH-010
  - TECH-031
  - TECH-033
  - GLO-001
  - GLO-018
  - TC-272
status: Done
assignee: []
milestone: MS-005
dependencies:
  - TASK-025
ordinal: 2
documentation: []
type: null
---

## Description
# List the decisions of a configured type in the console

## Goal

A project contributor can list the decisions of one configured decision type in the console and scan each non-archived decision by identifier, title, labels, type, status, and dates.

## Product context

The per-type list is the discovery surface for a decision type. REQ-004.003 fixes its row content and excludes archived decisions. After this task, a contributor can find a decision with `papyrus <slug> list` and open it with the view delivered by TASK-025.

## Scope

- Add a `list` verb to every configured decision type's command family.
- Inventory the decisions of the invoked type from the decision root when one type is configured, or from the type's directory when two or more are configured.
- Render one line per non-archived decision with the identifier, title, labels, type, status, creation date, and update date.
- Exclude decisions of every other configured type and every archived decision.
- Emit plain text by default and row values under `--json` without console formatting.
- Leave a type that the configuration does not declare without a command or list output.
- Keep the list read-only.

## Out of scope

- The single-record view, which TASK-025 delivers.
- Search; it belongs to REQ-009.001.
- Creating, editing, archiving, deleting, and status changes.
- List filters, limit, sort, watch, and readiness.
- Browser lists and browser routes.
- Adoption of legacy records and any stored schema change.

## Requirements

- `papyrus <slug> list` shows the identifier, title, type, status, creation date, and update date of each decision (REQ-004.003).
- `papyrus <slug> list` lists only the decisions of that type (REQ-004.003).
- Archived decisions are excluded from the list (REQ-004.003, REQ-004.002).
- The list prints plain text by default and honours the global `--json` option (REQ-001.004).
- The slug is the command name, and a type exists only when the configuration declares it (REQ-004.001).
- Labels and the decision type are part of the row, and front matter is authoritative for stored values (REQ-005.010, TECH-033).

## Technical specification

- TECH-033 shared rules: one line per record, a row that starts with the identifier and the title, archived records in no list, plain text by default, and JSON values without console formatting.
- TECH-033 Decision lists: the per-type list, the row fields including labels and the type, archived exclusion, and the absence of a shared cross-type command.
- TECH-009 Command tree and Decision command families: one family per configured slug, the fixed `list` verb, and no shared `decision` command.
- TECH-006 The `decision_types` Map and TECH-004 Record Layout: prefix, directory, one-type versus multi-type placement, and the `archive/` subfolder.
- TECH-031 General Keys and CLI and Browser Parity: labels and the type are read from stored metadata and shown verbatim.
- TECH-010 Decision confirms that labels are the stored general metadata; the type is derived from the identifier prefix.
- TECH-002 Common Options and Outcomes defines `--json` and the exit-code table.

## Test cases

- TC-272: `papyrus adr list` prints one line per non-archived `adr` decision with the identifier, title, type, status, creation date, and update date, while `--json` carries the same decisions, and no `bdr` or archived decision appears in either output.

## Vertical slice

- Schema: N/A; no stored key, identifier, or layout change.
- API: the `list` verb on the decision command family, the per-type decision inventory, and the row projection.
- UI: console list rows in plain text and JSON.
- Tests: integration tests for TC-272 plus unit tests for archived exclusion, other-type exclusion, and row content.
- Other affected surface: root help and per-family help for each configured decision slug.

## Prefactoring

Reuses the decision record loading, type derivation, and folder resolution delivered by TASK-025.

## Blocked by

- TASK-025 — View a decision record in the console

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: decision list integration tests covering TC-272
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: list two configured decision types with a non-archived and an archived decision in each, then repeat with `--json`

## Acceptance Criteria
- [ ] papyrus <slug> list prints one line per non-archived decision of that type, showing the identifier, title, labels, type, status, creation date, and update date.
- [ ] The list contains only decisions of the invoked type; decisions of other configured types and archived decisions do not appear.
- [ ] No shared decision list command exists, and the per-type list does not provide a cross-type listing.
- [ ] Plain text is the default, and the JSON output carries the same rows without console formatting.
- [ ] A decision type that is not configured has no command and produces no list output.
- [ ] papyrus --help lists each configured decision type's command family with its list verb.
- [ ] Listing decisions writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
