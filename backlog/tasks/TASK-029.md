---
id: TASK-029
title: "Avoid reading and parsing records twice when building browser lists"
created_date: '2026-12-06T17:02:37Z'
updated_date: '2026-12-06T19:05:33Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-006.016
  - REQ-006.004
  - NFR-007.002
  - NFR-004.005
  - TECH-031
  - TECH-033
  - TECH-015
  - TC-055
  - TC-064
  - TC-065
  - TC-264
  - TC-265
  - TC-266
  - TC-267
status: Done
assignee: []
milestone: MS-006
dependencies: []
ordinal: 3
documentation: []
type: null
---

## Description
# Avoid reading and parsing records twice when building browser lists

## Goal

The browser builds list rows from one projection per active record and leaves member loading to the record detail route, removing the second read and the per-parent directory scans.

## Product context

The list currently reads each active record to build a summary, then row hydration loads the same record again for status and slot values. For each grouped parent the second load also scans active and archive directories for members and discards the result. Large grouped lists repeat that scan per parent.

## Scope

- Extend the core list projection to carry the status and declared slot values resolved during the first read.
- Build browser rows from that projection so row hydration needs no second record load.
- Keep group-member loading on the record detail route only.
- Preserve row content, column order, sorting, collapsing, and the no-write guarantee.

## Out of scope

- Changing the detail page's member rendering or any record file format.
- Changing console list output or readiness rules.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-005.017: a browser list row carries identifier, title, labels, status and declared slots; grouped rows are merged, collapsed by default and read-only.
- REQ-006.016: every browser list uses one shared layout with sortable data columns and no reference list.
- REQ-006.004: browser lists read stored metadata and project declared fields without deriving values from the body.
- NFR-007.002: view pages stay within the 100 ms p95 target at 1,000 records.
- NFR-004.005: no cache, index, or sidecar store is created.

## Technical specification

- TECH-031 CLI and Browser Parity: both surfaces read stored metadata and project declared fields; status is shown as stored.
- TECH-033 Shared rules and Document lists: archived records are filtered before rows are built; console lists do not render slots.
- TECH-015 Shared list layout and Collapsible groups: column order, slot resolution, and member rows only for named groups.

## Test cases

- TC-055: generic document list rows omit the reference list and keep title and labels.
- TC-064: list rendering changes no record or front matter.
- TC-065: browser list views render from local data with no network access.
- TC-264, TC-265, TC-266: grouped browser lists start collapsed, show only expanded members, and expand without a reload.
- TC-267: a row shows identifier, title, labels, stored status and declared slot values in configured order.

## Vertical slice

- Schema: list projection gains status and slot values; no stored record format changes.
- API: list projection interface and browser row builder change together.
- UI: browser list rows render from the projection; markup and column order stay the same.
- Tests: projection assertions plus existing list, grouped-list, no-write and offline browser tests.
- Other affected surface: group-member loader call sites in the browser list path.

## Prefactoring

none.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace --locked from apps/.
- Automated tests: cargo test --workspace --locked --no-fail-fast from apps/.
- Integration or end-to-end tests: browser list tests for generic, grouped and slotted types, plus a read-count assertion.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: open a grouped list with several parents and confirm identical rows and no per-parent directory rescan.

## Acceptance Criteria
- [ ] Each browser document list row still shows the identifier, title, labels, stored status and declared slot values in configured column order, with no reference list (TC-055, TC-267).
- [ ] A grouped-record list starts fully collapsed, shows only the members of an expanded group, and expands one group without a page reload when JavaScript is enabled (TC-264, TC-265, TC-266).
- [ ] Instrumented list requests read and parse each active record once and perform no per-parent active-and-archive scan; member loading remains available to the record detail route.
- [ ] Rendering list views modifies no record or configuration file and requires no network access (TC-064, TC-065).
- [ ] The TECH-031, TECH-033 and TECH-015 sections describing list projection, row content and shared list layout still match the implemented code after the change; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
