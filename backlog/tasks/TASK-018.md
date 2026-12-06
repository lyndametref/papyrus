---
id: TASK-018
title: "View a Markdown document record in the console"
created_date: '2026-12-06T11:25:18Z'
updated_date: '2026-12-06T12:20:42Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.017
  - REQ-005.001
  - REQ-005.007
  - REQ-005.010
  - REQ-005.015
  - REQ-007.002
  - REQ-007.004
  - GLO-007
  - TECH-004
  - TECH-032
  - TECH-031
  - TC-059
  - TC-145
  - TC-165
  - TC-050
  - TC-261
  - TC-262
  - TC-263
status: Done
assignee: []
milestone: MS-004
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# View a Markdown document record in the console

## Goal

A project contributor can open any `simple-record` or `grouped-record` document record from the console and read its declared fields as formatted terminal output, or as raw values with `--json`.

## Product context

REQ-005.017 makes the single-record view the way a contributor reads documentation in context. After this task, a documented record can be inspected without opening its Markdown file, and the same read model feeds the later list and browser tasks.

## Scope

- Add `papyrus <slug> view <ID>` for every configured Markdown-backed document type.
- Load the record from the type's configured directory or its `archive/` subfolder.
- Parse YAML front matter, body sections under declared field headings, metadata-only fields, labels, references, and undeclared keys.
- Render one section per declared field in field-sequence order, headed by the field's display name; omit an optional field with no value and render a required field with no stored value as an empty section.
- Render Markdown field content with headings, emphasis, lists, tables, code, and quotes formatted for the terminal; keep the content readable under `--no-color`.
- Emit field values without console formatting under the global `--json` option.
- Render the `grouped-record` group view with a read-only member list in identifier order and the member view with a read-only group link.
- Resolve an archived record; reject an unknown identifier or a record of an unconfigured type as not found.

## Out of scope

- Creating, editing, archiving, deleting, changing status, or adopting a record.
- Listing records.
- The `formatted-record` view, which is a separate task.
- Browser presentation.
- Any stored schema change or write to a record or configuration file.

## Requirements

- Every Markdown record view renders one section per declared field in field-sequence order, headed by the field name (REQ-005.017).
- A field with no value contributes no section, except that a required field with no stored value renders as an empty section (REQ-005.017).
- Field content is rendered from Markdown with the console's advanced formatting, so headings, emphasis, lists, tables, code, and quotes are formatted rather than printed as raw source; `--no-color` disables styling and keeps the content readable; `--json` carries values without formatting (REQ-005.017).
- References are present on the single-record view (REQ-005.017, TECH-032).
- A metadata-only field is stored under its front-matter key and has no body section; an undeclared key is shown read-only after the declared fields (REQ-005.010, TECH-031).
- A grouped-record group view shows its members as a read-only list in identifier order, and a member view shows a read-only link to its group; membership is never a form control (REQ-005.001, TECH-032).
- An unknown record or a record of an unconfigured type is not viewable; an archived record is viewable (REQ-005.007, TECH-032).
- `--json` and `--no-color` follow the global options of REQ-001.004 and TECH-002.

## Technical specification

- TECH-032 shared rules define plain text as the default, `--json` values without console formatting, `--no-color` readability, references on every view, archived-record visibility, and not-found behavior for unknown or unconfigured records.
- TECH-032 Document views defines field-sequence sections, field-name headings, empty-section handling, advanced Markdown rendering, metadata-only field parity, and the grouped group/member view.
- TECH-031 CLI and Browser Parity requires the view to show at least the identifier, title, created and updated dates, labels when carried, references, and every declared field of the record's type and role, with stored values shown verbatim.
- TECH-031 Document Keys fix the field storage locations: a field under a body heading has no front-matter key, and a metadata-only field is stored under its key.
- TECH-033 Document lists does not apply to this view task.
- Exit codes follow REQ-001.004: a usage error is 2 and a missing record is 3.

## Test cases

- TC-059: the CLI view shows the record references for a config-defined document type while the list omits them.
- TC-145: viewing the record shows a metadata-only field value read from the front matter without a body duplicate.
- TC-165: the CLI and browser show an undeclared front-matter key read-only after the declared fields, and saving does not remove it.
- TC-261: headings, emphasis, lists, tables, code, and quotes are formatted for the terminal rather than printed as raw Markdown source.
- TC-262: `--no-color` emits no ANSI escape sequences and keeps the field content readable.
- TC-263: a required field with no stored value renders an empty section while an empty optional field contributes no section.
- TC-050: an identifier containing an embedded newline is rejected with the validation outcome and writes nothing.

## Vertical slice

- Schema: N/A; no stored attribute or front-matter key changes.
- API: the document view command, the document read and field-projection model, and the terminal view renderer.
- UI: the console single-record view for simple-record and grouped-record types, including the `--json` and `--no-color` modes.
- Tests: integration tests for TC-059, TC-145, TC-165, TC-261, TC-262, TC-263, and TC-050 plus unit tests for field-section ordering and Markdown formatting.
- Other affected surface: command dispatch and help for the configured document slug.

## Prefactoring

none

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: document view integration tests covering TC-059, TC-145, TC-165, TC-261, TC-262, TC-263, and TC-050
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: view a simple-record, a grouped group, and a grouped member with every field populated, with an empty optional field, with a required empty field, with `--no-color`, and with `--json`

## Acceptance Criteria
- [ ] papyrus <slug> view <ID> for a configured simple-record type prints one section per declared field in field-sequence order, each headed by the field's display name.
- [ ] A declared field with no value contributes no section; a required field with no stored value renders as an empty section.
- [ ] Field content is rendered from Markdown so headings, emphasis, lists, tables, code, and quotes are formatted for the terminal rather than printed as raw source.
- [ ] --no-color disables the console styling and the field content remains readable.
- [ ] --json carries the field values with no console formatting.
- [ ] The view shows the record references; a metadata-only field is shown from front matter without a body section; an undeclared front-matter key is shown read-only after the declared fields.
- [ ] A grouped-record group view shows its role field sections followed by a read-only member list in identifier order; a member view shows its role field sections and a read-only group link, with no membership control.
- [ ] An unknown identifier or a record of a type that is not configured produces no view and is reported as not found; an archived record is viewable with its stored status.
- [ ] An identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- [ ] Viewing the record writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
