---
id: TASK-023
title: "View a Markdown document record in the browser"
created_date: '2026-12-06T11:26:33Z'
updated_date: '2026-12-06T14:16:50Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-005.001
  - REQ-005.007
  - REQ-005.010
  - REQ-006.004
  - REQ-006.010
  - REQ-006.014
  - TECH-004
  - TECH-015
  - TECH-018
  - TECH-031
  - TECH-035
  - TECH-036
  - NFR-001.003
  - NFR-002.002
  - NFR-004.005
  - NFR-005.001
  - NFR-007.002
  - TC-028
  - TC-030
  - TC-032
  - TC-050
  - TC-058
  - TC-167
  - TC-169
  - TC-179
  - TC-182
  - TC-192
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-018
  - TASK-021
ordinal: 6
documentation: []
type: null
---

## Description
# View a Markdown document record in the browser

## Goal

A project contributor can open a `simple-record` or `grouped-record` document in the browser and read its declared fields, its references, and, for a grouped record, its members or its owning group.

## Product context

REQ-005.017 makes the browser single-record view the reading surface for documentation. No browser implementation exists at planning time, so this task extends the minimal browser surface delivered by the list task and the console projection from the console view task.

## Scope

- Add the browser single-record route `GET /records/{id}` for every configured Markdown-backed document type.
- Resolve the identifier against the active directory listing of the enabled type and its archive subfolder, never by joining a request value to a filesystem path.
- Render one section per declared field in field-sequence order, headed by the field name; omit an empty optional field and render a required field with no stored value as an empty section.
- Convert displayed prose fields from Markdown to HTML server-side, escaping raw HTML, and use the standard rendering pipeline for headings, paragraphs, emphasis, lists, tables, code, blockquotes, and links.
- Show the References disclosure with server-side links for resolving references and plain text for unresolved ones.
- Render a grouped group view with a read-only member list in identifier order and a member view with a read-only link to its group.
- Return the shared not-found page for an unknown identifier or an unconfigured type; serve an archived record.
- Keep the page server-rendered, offline, and usable without JavaScript.

## Out of scope

- The formatted-record HTML view, which is a separate task.
- The list routes and their grouped collapsing, which are separate tasks.
- Editing, creating, archiving, deleting, or adopting a record.
- Browser chrome, single-record layout, status filtering, sorting, and action placement owned by the browser UI specification and REQ-006.016.
- Any stored schema change or write to a record or configuration file.

## Requirements

- Every configured document type is viewable from the browser (REQ-005.017).
- A Markdown single-record view renders one section per declared field in field-sequence order, headed by the field name; a field with no value contributes no section except that a required field with no stored value renders an empty section (REQ-005.017).
- The References disclosure is present on every Markdown single-record view; a resolving reference is a link and an unresolved one is plain text (REQ-005.017, REQ-006.010).
- A grouped group view shows a read-only member list in identifier order; a member view shows a read-only group link; membership is never a form control (REQ-005.001, REQ-006.014).
- An unknown record or a record of an unconfigured type is not viewable and returns the shared not-found page; an archived record is viewable (REQ-005.007, REQ-006.014).
- The view is server-rendered, works offline, and requires no network access (TECH-015, TECH-018, NFR-001.003).
- The interface renders and is usable in Firefox 115 and later with no layout breakage (NFR-005.001).

## Technical specification

- TECH-036 Route table defines `GET /records/{id}`, exact-match identifier resolution, percent-decoding in a single pass, and the shared not-found page for an unknown route, unknown identifier, or record of an unconfigured type.
- TECH-015 Descriptor-driven surface requires one template set and a descriptor that selects model-specific view sections and field renderers, with no per-type handler or string.
- TECH-018 Browser rendering converts every displayed prose field from Markdown to HTML at render time, escapes raw HTML, and renders server-side from embedded templates.
- TECH-018 Rendered fields and surfaces limits rendering to prose fields and introduces no separate record-body view.
- TECH-015 Reference links resolves references server-side against the identifier index and emits a local link only when a record resolves.
- TECH-031 CLI and Browser Parity requires the browser view to show the same metadata values as the command line and to show at least the identifier, title, created and updated dates, labels, references, and every declared field.
- TECH-004 Record Layout places active records in the type directory and archived records in its `archive/` subfolder.
- TECH-034 Input sanitization applies to the identifier and request values before lookup.
- NFR-007.002 sets the view latency target at 1,000 records; verify with the release-level method in TECH-035.

## Test cases

- TC-058: a generic document single view shows the collapsible References section with both references, the labels, the record body, and the metadata.
- TC-167: a list row renders no reference list while each detail view shows a References disclosure with the references.
- TC-169: a group view shows the group field sections followed by a read-only member list in member ID order, and a member view shows the member field sections and a read-only link to its group.
- TC-192: an unknown or unconfigured address returns status 404 and the shared not-found page while an archived record returns status 200 and its view.
- TC-032: a resolving reference is a hyperlink and an unresolved reference is plain text without an error.
- TC-028: the single-record view renders and stays usable with JavaScript disabled.
- TC-030: the single-record layout renders in Firefox 115 and later without layout breakage.
- TC-050: an identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- TC-179: view p95 stays below 100 ms at 1,000 records under the benchmark protocol.
- TC-182: the benchmark protocol uses warm-up, sequential measured runs, and recorded hardware.
- No dedicated test case exists for Markdown-to-HTML field rendering; TECH-018 Browser rendering specifies it.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: the browser single-record route, the descriptor-selected view sections, and the Markdown-to-HTML pipeline.
- UI: the browser single-record page for simple-record and grouped-record types, including the References disclosure and grouped member list or group link.
- Tests: in-process route tests and integration tests for TC-058, TC-167, TC-169, TC-192, TC-032, TC-028, TC-030, TC-050, TC-179, and TC-182.
- Other affected surface: embedded templates and rendering assets.

## Prefactoring

Reuses the browser route table and server delivered by TASK-021 and the document field projection delivered by TASK-018.

## Blocked by

- TASK-018 — View a Markdown document record in the console
- TASK-021 — List document records in the browser

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: browser view integration tests covering TC-058, TC-167, TC-169, TC-192, TC-032, TC-028, TC-030, TC-050, TC-179, and TC-182
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: open a simple record, a group, and a member in Firefox with JavaScript enabled and disabled, confirm field order, references, member list, group link, an archived record, and an unknown identifier

## Acceptance Criteria
- [ ] The browser single-record route renders one section per declared field for a Markdown document record in field-sequence order, each headed by the field name; an empty optional field contributes no section and a required field with no stored value renders an empty section.
- [ ] Field content is converted from Markdown to HTML server-side for headings, paragraphs, emphasis, strong text, lists, tables, code, blockquotes, and links, and raw HTML is escaped.
- [ ] The References disclosure is present and lists the record references; a reference that resolves is a link and an unresolved reference is plain text.
- [ ] A grouped-record group view shows its role field sections followed by a read-only member list in identifier order, and a member view shows its role field sections and a read-only link to its group, with no membership control.
- [ ] An unknown identifier or a record of an unconfigured type returns the shared not-found page with status 404; an archived record returns status 200 and renders its view.
- [ ] The view works with JavaScript disabled and makes no outbound network request.
- [ ] The view renders in Firefox 115 and later without layout breakage.
- [ ] An identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- [ ] Rendering the view writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
