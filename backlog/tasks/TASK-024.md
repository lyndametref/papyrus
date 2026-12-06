---
id: TASK-024
title: "Serve a formatted record as its HTML document in the browser"
created_date: '2026-12-06T11:26:45Z'
updated_date: '2026-12-06T14:26:20Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.008
  - REQ-005.017
  - REQ-005.007
  - REQ-006.014
  - TECH-004
  - TECH-018
  - TECH-031
  - TECH-036
  - NFR-001.003
  - NFR-002.002
  - NFR-004.005
  - NFR-005.001
  - TC-029
  - TC-050
  - TC-192
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-019
  - TASK-021
ordinal: 7
documentation: []
type: null
---

## Description
# Serve a formatted record as its HTML document in the browser

## Goal

A project contributor can open a `formatted-record` in the browser and receive its own HTML document, with no field sections and no uniform Markdown metadata layout.

## Product context

`formatted-record` types hold HTML artifacts. REQ-005.017 and REQ-005.008 require the browser to serve the record's HTML document directly, so a design artifact keeps its own layout and metadata instead of being wrapped in the Markdown record view.

## Scope

- Add the `formatted-record` branch of the browser single-record route.
- Serve the record's HTML document with status 200.
- Apply no field sections and no uniform Markdown metadata layout.
- Keep the record title in the HTML `<title>` element, and the status and references in the HTML metadata comment; preserve the comment.
- Return the shared not-found page with status 404 for an unknown identifier or a record of an unconfigured type.
- Serve an archived formatted record with status 200.
- Serve the document offline and without writing any persistent state.

## Out of scope

- The Markdown single-record view, which is a separate task.
- Creating, editing, approving, drafting, archiving, or deleting a formatted record.
- The list routes and grouped collapsing.
- Browser chrome, layout, status filtering, sorting, and action placement.
- Adding YAML front matter or any stored metadata change.

## Requirements

- A `formatted-record` record is served in the browser as its HTML document, with no field sections and no uniform Markdown metadata layout (REQ-005.008, REQ-005.017).
- The metadata keys are exactly `status` and `references`, read from the HTML metadata comment; the title is the content of the HTML `<title>` element (REQ-005.008).
- An unknown record or a record of an unconfigured type is not viewable and returns the shared not-found page; an archived record is viewable (REQ-005.007, REQ-006.014).
- The browser serves the document offline and requires no network access (NFR-001.003).
- The interface renders and is usable in Firefox 115 and later with no layout breakage (NFR-005.001).
- Rendering writes no record, configuration, or other persistent file (NFR-004.005).

## Technical specification

- TECH-036 Route table defines `GET /records/{id}` and the shared not-found page for an unknown route, unknown identifier, or record of an unconfigured type; the identifier is resolved by exact match against the active directory listing.
- TECH-018 Browser rendering is the server-side rendering pipeline; the formatted record's HTML body is served as its document rather than converted as a Markdown prose field.
- TECH-031 Front-Matter Block says formatted records carry no front matter; their status and references stay in the HTML metadata comment and their title is the HTML `<title>` element.
- TECH-004 Record Layout places active formatted records in the type directory and archived records in its `archive/` subfolder.
- REQ-005.008 fixes the metadata keys to exactly `status` and `references` and the states to `draft` and `approved`.
- TECH-034 Input sanitization applies to the identifier and request values before lookup.
- NFR-001.003 requires offline operation and no outbound request.

## Test cases

- TC-029: the browser serves the formatted record HTML document and does not apply the uniform Markdown record metadata layout.
- TC-192: an unknown or unconfigured address returns status 404 and the shared not-found page while an archived record returns status 200 and its view.
- TC-050: an identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- No dedicated test case exists for the formatted-record HTML metadata comment in the browser; REQ-005.008 and TECH-031 specify it.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: the formatted-record branch of the browser single-record route and the HTML document response.
- UI: the served formatted-record HTML document with its embedded metadata comment.
- Tests: in-process route tests and integration tests for TC-029, TC-192, and TC-050.
- Other affected surface: route dispatch and the HTML/document response path.

## Prefactoring

Reuses the browser route table and server delivered by TASK-021 and the formatted-record read model delivered by TASK-019.

## Blocked by

- TASK-019 — View a formatted record in the console
- TASK-021 — List document records in the browser

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: formatted-record browser integration tests covering TC-029, TC-192, and TC-050
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: open a draft and an approved formatted record and an archived one in Firefox, confirm the HTML document is served unchanged, the metadata comment survives, and an unknown identifier shows the not-found page

## Acceptance Criteria
- [ ] The browser single-record route for a formatted-record returns status 200 and serves the record HTML document.
- [ ] The response applies no field sections and no uniform Markdown metadata layout.
- [ ] The record title, state, and references remain those held in the HTML title element and HTML metadata comment, and the comment is preserved.
- [ ] An unknown identifier or a record of an unconfigured type returns the shared not-found page with status 404; an archived formatted record returns status 200 and serves its HTML document.
- [ ] An identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- [ ] The response is served offline with no outbound request and writes no persistent state.
- [ ] The document renders in Firefox 115 and later without layout breakage.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
