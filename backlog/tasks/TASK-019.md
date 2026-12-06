---
id: TASK-019
title: "View a formatted record in the console"
created_date: '2026-12-06T11:25:31Z'
updated_date: '2026-12-06T12:34:51Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.008
  - REQ-005.017
  - REQ-005.010
  - GLO-008
  - TECH-004
  - TECH-032
  - TECH-031
  - TC-059
  - TC-029
  - NFR-002.002
  - NFR-004.005
  - TC-050
status: Done
assignee: []
milestone: MS-004
dependencies:
  - TASK-018
ordinal: 2
documentation: []
type: null
---

## Description
# View a formatted record in the console

## Goal

A project contributor can open a `formatted-record` document from the console and read its fixed metadata block, with no field sections and no labels list.

## Product context

`formatted-record` types hold HTML artifacts rather than Markdown fields. REQ-005.017 and REQ-005.008 require the console to present their fixed metadata instead of field sections, so a design artifact can be identified and its references followed without opening the HTML file.

## Scope

- Add `papyrus <slug> view <ID>` for every configured `formatted-record` type.
- Read the title from the HTML `<title>` element and the status and references from the HTML metadata comment.
- Render the fixed metadata block with exactly `status` and `references` instead of field sections.
- Show no labels list.
- Emit the identifier, title, status, and references under the global `--json` option without console formatting.
- Resolve an archived record; reject an unknown identifier or a record of an unconfigured type as not found.

## Out of scope

- Creating, editing, approving, drafting, archiving, or deleting a formatted record.
- Listing formatted records.
- Markdown field-section rendering, which belongs to the Markdown view task.
- Browser presentation.
- Adding YAML front matter or any stored metadata change.

## Requirements

- Every configured `formatted-record` type has a console view (REQ-005.017).
- A `formatted-record` command-line view renders the fixed metadata block instead of field sections (REQ-005.017, REQ-005.008).
- The metadata keys are exactly `status` and `references`, read from the HTML metadata comment; the title is the content of the HTML `<title>` element (REQ-005.008, REQ-005.010, GLO-008).
- The console view shows no labels list for a formatted record (REQ-006.004).
- `--json` carries values without console formatting, and `--no-color` leaves content readable (TECH-032 shared rules).
- An unknown record or a record of an unconfigured type is not viewable; an archived record is viewable (REQ-005.007, TECH-032).

## Technical specification

- TECH-032 shared rules define plain text as the default, `--json` values without console formatting, `--no-color` readability, references on every view, archived-record visibility, and not-found behavior.
- TECH-032 Document views says a `formatted-record` view renders the fixed metadata block instead of field sections.
- TECH-031 Front-Matter Block says formatted records carry no front matter; their status and references stay in the HTML metadata comment and their title is the HTML `<title>` element.
- TECH-031 CLI and Browser Parity requires stored values to be shown verbatim and the command line and browser to display the same metadata values.
- TECH-004 Record Layout places the record in the type's directory or its `archive/` subfolder.
- Exit codes follow REQ-001.004: a usage error is 2 and a missing record is 3.

## Test cases

- TC-059: the CLI view keeps the record references while a list omits them.
- TC-029: the formatted-record view is excluded from the uniform Markdown layout; the browser half is covered by the later browser task.
- TC-050: an identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- No dedicated console formatted-record view test case exists beyond the metadata-block assertion in TC-029; TECH-032 Document views specifies the metadata block.

## Vertical slice

- Schema: N/A; no stored attribute or front-matter key changes.
- API: the formatted-record read model and the console formatted-record view renderer.
- UI: the console fixed metadata block and its `--json` output.
- Tests: integration tests for TC-059, TC-029, and TC-050 plus unit tests for HTML title and metadata-comment extraction.
- Other affected surface: command dispatch and help for configured formatted-record slugs.

## Prefactoring

Reuses the document view command and read model delivered by TASK-018.

## Blocked by

- TASK-018 — View a Markdown document record in the console

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: formatted-record view integration tests covering TC-059, TC-029, and TC-050
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: view a draft and an approved formatted record, an archived one, and repeat with `--json` and `--no-color`

## Acceptance Criteria
- [ ] papyrus <slug> view <ID> for a configured formatted-record type prints the fixed metadata block with exactly the status and references keys instead of field sections.
- [ ] The view reads the record title from the HTML title element and shows it, and shows no labels list.
- [ ] --json carries the record identifier, title, status, and references as values with no console formatting.
- [ ] An unknown identifier or a record of a type that is not configured produces no view and is reported as not found; an archived formatted record is viewable with its stored status.
- [ ] An identifier containing an embedded newline is rejected with the validation outcome and writes nothing.
- [ ] Viewing the record writes no record file, adds no YAML front matter, and creates no other persistent state.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
