---
id: TASK-021
title: "List document records in the browser"
created_date: '2026-12-06T11:26:00Z'
updated_date: '2026-12-06T13:12:12Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-005.007
  - REQ-005.008
  - REQ-006.004
  - REQ-006.014
  - REQ-006.016
  - REQ-007.002
  - REQ-007.004
  - TECH-004
  - TECH-014
  - TECH-015
  - TECH-031
  - TECH-034
  - TECH-036
  - NFR-001.003
  - NFR-002.002
  - NFR-004.005
  - NFR-005.001
  - NFR-007.002
  - TC-055
  - TC-056
  - TC-057
  - TC-061
  - TC-062
  - TC-064
  - TC-065
  - TC-267
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-020
ordinal: 4
documentation: []
type: null
---

## Description
# List document records in the browser

## Goal

A project contributor can open the browser list of any configured document type and scan its records by identifier, title, labels, status, and declared slots, with no reference list and no archived records.

## Product context

REQ-005.017 requires every configured document type to be listable in the browser. No browser implementation exists at planning time, so this task delivers the first browser document surface: the minimal server, route table, descriptors, and templates that the later browser tasks extend.

## Scope

- Add the minimal browser server and the document list route `GET /types/<slug>/records` for every configured document type.
- Render the shared list layout with the identifier, title, labels when the model carries them, status, and the type's declared slots in configured order.
- Render a `formatted-record` row with the title only in its title cell and no labels.
- Exclude the reference list from every row and exclude every archived record.
- Resolve slot values from the type's configuration entry at render time.
- Return the shared not-found page for an unconfigured slug or unknown route.
- Serve the page server-side with no outbound network request.

## Out of scope

- The grouped-record hierarchical row variant and collapsing, which are a separate task.
- The single-record view routes, which are separate tasks.
- Status-filter semantics, column sorting, action placement, shared chrome, the full browser command surface, port selection, and automatic browser opening.
- Creating, editing, archiving, deleting, or adopting a record.
- Any stored schema change or write to a record or configuration file.

## Requirements

- Every configured document type is listable from the browser (REQ-005.017).
- A browser list row uses the shared list layout and carries the identifier, the title, the labels when the model carries them, the status, and the type's declared slots; a `formatted-record` row carries no labels (REQ-005.017, REQ-006.016).
- No list carries a reference list (REQ-005.017).
- Archived records appear in no list (REQ-005.007, REQ-006.016).
- Slot values come from the type's configuration entry (REQ-005.017, REQ-007.002).
- A type added by configuration becomes available in the browser without a code change (REQ-006.014).
- Browser lists are server-rendered, work offline, and require no network access (TECH-015, NFR-001.003).
- The interface renders and is usable in Firefox 115 and later with no layout breakage (NFR-005.001).

## Technical specification

- TECH-036 Route table defines `GET /types/<slug>/records` and requires an unknown route or an unknown slug to produce the shared not-found page; route lookup uses the configured slug and never a filesystem path.
- TECH-015 Shared list layout fixes the data column order and row structure; action placement remains owned by REQ-006.016 and is not implemented here.
- TECH-015 Descriptor-driven surface requires one template set for every document type and a descriptor built from one validated configuration snapshot, with `record_name`, `plural`, order, summary, slots, and field metadata.
- TECH-015 Reference links are absent from list rows; references appear only in the single-record view.
- TECH-031 General Keys and Document Keys define the stored identifier, title, labels, and status values the row reads.
- TECH-004 Record Layout places active records in the type directory and archived records in its `archive/` subfolder.
- TECH-014 Offline operation and Browser compatibility require no outbound request and Firefox 115 support.
- TECH-034 Input sanitization applies to the route slug and any request value before lookup.
- TECH-033 Document lists does not apply to browser rows; slots are a browser column.

## Test cases

- TC-055: a Notes list row shows no reference list, no empty or expandable reference element, and still shows the title and labels.
- TC-056: a newly configured Recipes type gets a list with no reference list and no per-type presentation configuration.
- TC-057: the shared layout keeps the fixed data column order and shell layout; the status-filter step belongs to REQ-006.014 and is not part of this task.
- TC-061: task, milestone, release, document, and decision list views all omit the reference list while the single-record view keeps references.
- TC-062: a formatted-record list shows the title in the title cell with no labels and no reference list.
- TC-064: list rendering leaves every record file and the configuration unchanged.
- TC-065: browser list views render completely from local data with network access disabled.
- TC-267: each row shows the identifier, title, labels, stored status, and declared slot values in configured order, with an empty cell for an empty slot.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: the browser document list route, the configuration descriptor, and the grouped-independent row projection.
- UI: the shared browser list page for every configured document type, including the status and declared slot columns.
- Tests: in-process route tests and integration tests for TC-055, TC-056, TC-057, TC-061, TC-062, TC-064, TC-065, and TC-267.
- Other affected surface: the browser binary entry point, the embedded template and stylesheet assets, and route help.

## Prefactoring

Reuses the document inventory, formatted-record read model, and console row content delivered by TASK-020.

## Blocked by

- TASK-020 — List document records in the console

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: browser list integration tests covering TC-055, TC-056, TC-057, TC-061, TC-062, TC-064, TC-065, and TC-267
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: open each configured type's list in Firefox, confirm identifier, title, labels, status, and slots, an absent reference list, an absent archived record, and reload with the network disabled

## Acceptance Criteria
- [ ] papyrus-browser serves the document-type list route for every configured document type, and an unconfigured slug returns the shared not-found page.
- [ ] Each row uses the shared list layout and carries the identifier, the title, the labels when the model carries them, the status, and each declared slot value in configured order.
- [ ] A formatted-record row carries the title only in its title cell and carries no labels, while its identifier and status are still shown.
- [ ] No list row shows a reference list.
- [ ] Archived records appear in no row.
- [ ] Slot values come from the type's configuration entry, and a type added by configuration appears in the browser without a code change.
- [ ] The list is server-rendered, works without JavaScript, and makes no outbound network request.
- [ ] The list renders in Firefox 115 and later without layout breakage.
- [ ] Rendering the list writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
