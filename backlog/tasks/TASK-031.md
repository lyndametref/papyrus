---
id: TASK-031
title: "Assert route outcomes in the browser read-only rendering test"
created_date: '2026-12-06T17:02:53Z'
updated_date: '2026-12-06T19:36:28Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-006.002
  - REQ-006.004
  - REQ-006.016
  - NFR-004.005
  - TECH-014
  - TECH-015
  - TECH-021
  - TC-028
  - TC-032
  - TC-064
  - TC-065
status: Done
assignee: []
milestone: MS-006
dependencies: []
ordinal: 5
documentation: []
type: null
---

## Description
# Assert route outcomes in the browser read-only rendering test

## Goal

The browser read-only rendering test proves both that each route returned its expected status and that rendering changed no file.

## Product context

The test currently discards every response and only compares before-and-after file snapshots. A regression that makes every request return 404 or 500 before rendering would still pass. The grouped-list read-only test already asserts a successful response for each route it exercises.

## Scope

- Assert the expected status for each successful, missing and invalid route in the read-only rendering test.
- Keep the existing before-and-after file snapshot comparison.
- Cover all routes the test renders so no response is silently discarded.
- Leave production route, rendering, and validation behavior unchanged.

## Out of scope

- Changing browser handlers, status codes, or error pages.
- Changing record or configuration files as part of the test.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-006.002: papyrus-browser serves the web UI over backlog, decision and document records.
- REQ-006.004: browser views read stored metadata and carry no list reference list.
- REQ-006.016: every browser list uses the shared layout; archived records appear in no list.
- NFR-004.005: application state persists only in managed records and the project configuration.

## Technical specification

- TECH-014 Console output and Offline operation: the server logs request status and serves from local data only.
- TECH-015 Descriptor-driven surface, Shared list layout and No-JavaScript baseline: one template set and server-rendered navigation.
- TECH-021 Request validation: Host and POST Origin checks return 403 before routing, and static lookup misses return 404.

## Test cases

- TC-028: a single-record view works with JavaScript disabled.
- TC-032: resolvable references render as links and unresolved ones as plain text.
- TC-064: list rendering changes no record or front matter.
- TC-065: browser list views need no network access.

## Vertical slice

- Schema: N/A — no stored format changes.
- API: N/A — no production interface changes.
- UI: N/A — no rendered markup changes.
- Tests: route status assertions added to the read-only rendering test; snapshot comparison retained.
- Other affected surface: none.

## Prefactoring

none.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace --locked from apps/.
- Automated tests: cargo test --workspace --locked -p papyrus-browser from apps/.
- Integration or end-to-end tests: read-only rendering test before and after an injected 404/500 regression to confirm the test fails.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: inspect the test to confirm every exercised route has a status assertion.

## Acceptance Criteria
- [ ] The read-only rendering test asserts the expected status for every successful, missing and invalid route it exercises before comparing the before-and-after file snapshots.
- [ ] No record file or configuration file is modified by read-only rendering and the views render from local data with no network access (TC-064, TC-065).
- [ ] A single-record view still works with JavaScript disabled and unresolved references render as plain text without an error (TC-028, TC-032).
- [ ] A regression that makes every request return 404 or 500 before rendering fails the read-only rendering test.
- [ ] The TECH-014, TECH-015 and TECH-021 sections describing the browser server, shared list layout and request validation still match the implemented code after the change; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
