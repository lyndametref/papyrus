---
id: TASK-022
title: "Merge and collapse grouped-record rows in the browser list"
created_date: '2026-12-06T11:26:13Z'
updated_date: '2026-12-06T13:30:50Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-005.001
  - REQ-006.016
  - TECH-004
  - TECH-015
  - TECH-036
  - NFR-004.005
  - NFR-005.001
  - TC-135
  - TC-166
  - TC-064
  - TC-264
  - TC-265
  - TC-266
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-021
ordinal: 5
documentation: []
type: null
---

## Description
# Merge and collapse grouped-record rows in the browser list

## Goal

A project contributor can scan a `grouped-record` browser list as merged group-and-member rows and can hide or show one group's members without disturbing the rest of the list.

## Product context

REQ-005.017 requires a grouped list to merge group records and their members in group order, then member order within a group, with each group collapsible and fully collapsed by default. This task extends the browser list delivered by the previous task and keeps member rows read-only.

## Scope

- Render group rows and read-only member rows through the hierarchical row variant in the grouped-record browser list.
- Merge the rows in group order, then member order within each group.
- Add a toggle to every group row; start the list fully collapsed.
- Provide the no-JavaScript toggle as a link to the list URL with a repeatable `expanded=<group-id>` parameter and render member rows only for the named groups.
- Provide the JavaScript toggle that flips the `hidden` attribute on the group's member rows without a reload and updates `aria-expanded`.
- Make the toggle keyboard operable and expose `aria-expanded`.
- Ignore an `expanded` value that names no group in the current list.
- Keep each toggle scoped to its own group's member rows.

## Out of scope

- The simple-record and formatted-record list rows, which belong to the previous task.
- Single-record views.
- Status-filter semantics, column sorting, action placement, and shared chrome.
- Creating, editing, archiving, deleting, or adopting a record.
- Any stored schema change or write to a record or configuration file.

## Requirements

- A `grouped-record` list shows group records and their members merged in group order, then member order within each group, with member rows read-only (REQ-005.001, REQ-005.017).
- Each group row is collapsible, hides or shows only its own member rows, and the list is fully collapsed by default (REQ-005.017).
- A `grouped-record` list uses the hierarchical row variant in merged group-then-member order (REQ-006.016).
- Member rows are read-only and carry no reference list (REQ-005.017, REQ-006.016).
- The list is server-rendered and works without JavaScript; the interface renders and is usable in Firefox 115 and later (TECH-015, NFR-005.001).

## Technical specification

- TECH-015 Collapsible groups requires a toggle on every group row, a fully collapsed default, the repeatable `expanded=<group-id>` link without JavaScript, the JavaScript `hidden` flip with updated `aria-expanded`, keyboard operability, ignoring an unknown group value, and scoping the toggle to that group's member rows.
- TECH-015 Shared list layout requires a grouped list to use the hierarchical row variant and to keep group order unchanged.
- TECH-036 Route table keeps the list route fixed and resolved from the configured slug.
- TECH-004 Record Layout places active group and member records in the type directory and archived records in its `archive/` subfolder.
- TECH-015 no-JavaScript baseline makes the merge and collapse links server-rendered.
- NFR-005.001 requires the result to render without layout breakage in Firefox 115 and later.

## Test cases

- TC-135: a bundle list prints BND-001, its members in member order, BND-002, then its member, with each group row followed by only its own members.
- TC-166: no group row and no member row renders a reference list or an expandable reference control.
- TC-264: a grouped-record browser list starts with both group rows shown, no member row visible, and every group reporting collapsed.
- TC-265: opening the list with BND-001 expanded shows only BND-001's members, leaves BND-002 collapsed, and reports the expanded state on the correct group.
- TC-266: with JavaScript enabled, activating the BND-001 toggle shows its members without a page reload and leaves BND-002 unchanged.
- TC-064: rendering the list leaves every record file and the configuration unchanged.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: the hierarchical row projection, the `expanded` query parameter, and the group-order merge.
- UI: group rows with toggles, read-only member rows, and the collapsed default.
- Tests: integration tests for TC-135, TC-166, TC-264, TC-265, TC-266, and TC-064 plus tests for the unknown-group ignore and keyboard and `aria-expanded` behavior.
- Other affected surface: the embedded list template and the optional toggle script.

## Prefactoring

Reuses the browser list route, shared layout, and descriptor delivered by TASK-021.

## Blocked by

- TASK-021 — List document records in the browser

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: grouped list integration tests covering TC-135, TC-166, TC-264, TC-265, TC-266, and TC-064
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: open a grouped list with two groups, confirm both start collapsed, expand one group with and without JavaScript, confirm the other group is unchanged, and open an `expanded` value that names no group

## Acceptance Criteria
- [ ] A grouped-record browser list renders group rows and read-only member rows through the hierarchical row variant, merged in group order and then member order within each group.
- [ ] Each group row carries a toggle, and the list is fully collapsed by default so member rows are hidden until their group is named.
- [ ] Without JavaScript, the toggle is a link to the list URL with a repeatable expanded group parameter, and the server renders member rows only for the named groups.
- [ ] With JavaScript, the toggle flips the hidden attribute on that group's member rows without a reload and updates aria-expanded.
- [ ] The toggle exposes aria-expanded and is operable from the keyboard.
- [ ] An expanded value that names no group in the current list is ignored.
- [ ] Toggling affects only the selected group's member rows; the group row and every other group are unchanged.
- [ ] Member rows are read-only and carry no reference list.
- [ ] Rendering the grouped list writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
