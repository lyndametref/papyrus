---
id: TASK-027
title: "Share common backlog front matter and remove the task body re-export module"
created_date: '2026-12-06T17:02:20Z'
updated_date: '2026-12-06T17:36:50Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.010
  - REQ-002.001
  - REQ-002.005
  - REQ-002.006
  - NFR-004.001
  - TECH-031
  - TECH-007
  - TECH-010
  - TC-003
  - TC-232
  - TC-239
  - TC-241
  - TC-243
  - TC-244
status: Done
assignee: []
milestone: MS-006
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# Share common backlog front matter and remove the task body re-export module

## Goal

Task, milestone, and release parsers use one shared definition of the seven common front-matter fields, and the task parser imports its body helpers from the shared body module, with no stored-format change.

## Product context

Today changing a common field or its defaults requires three parser edits. After this task a maintainer changes it once while each record type keeps its own fields and parsing behavior. Users see no change in task, milestone, or release files.

## Scope

- Define the common front-matter fields (id, title, status, labels, references, created_date, updated_date) once in the shared backlog record front-matter module and reuse it from the task, milestone, and release front-matter parsers.
- Keep each type's own fields, defaults, and parsing behavior unchanged.
- Import criteria and description helpers in the task parser from the shared backlog body module; remove the task body module that only re-exports those helpers.
- Keep serialization and file layout unchanged.

## Out of scope

- Changing any documented front-matter key, status rule, or date format.
- Changing document records, decision records, the browser list projection, or the Seed.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-005.010: every managed Markdown record carries id, title, status, labels, references, created_date and updated_date; front matter is authoritative for the keys it carries.
- REQ-002.001, REQ-002.005, REQ-002.006: tasks, milestones and releases keep their documented attributes and commands.
- NFR-004.001: persisted data is UTF-8 text with no binary content.

## Technical specification

- TECH-031 Front-Matter Block, General Keys and Serialization: seven general keys on every managed Markdown record; dates quoted as ISO-8601 UTC.
- TECH-007 Engine-Owned Keys and Single Writer: title, status and group are engine-owned; one writer applies operations atomically.
- TECH-010 Built-in Record Attributes: task, milestone and release attributes are fixed by Papyrus and are not declared in configuration.

## Test cases

- TC-003: tasks with @-prefixed assignees parse and retain full metadata.
- TC-232: task and milestone acceptance criteria are stored as contiguous numbered bullets.
- TC-239: an unknown front-matter key is ignored and survives every write.
- TC-241, TC-243, TC-244: task, milestone and release views show every documented field.

## Vertical slice

- Schema: shared common front-matter definition in the backlog record front-matter module; per-type fields remain local.
- API: front-matter parse and serialize interfaces used by the three backlog parsers keep their behavior.
- UI: N/A — no console or browser presentation behavior changes.
- Tests: per-type front-matter parse and write tests plus shared common-field coverage.
- Other affected surface: N/A.

## Prefactoring

none.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace --locked from apps/.
- Automated tests: cargo test --workspace --locked --no-fail-fast from apps/.
- Integration or end-to-end tests: task, milestone and release create and view round-trips with full metadata.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: compare a task, milestone and release file before and after to confirm identical front matter and body.

## Acceptance Criteria
- [ ] Task, milestone and release front matter still carries exactly the seven general keys id, title, status, labels, references, created_date and updated_date with quoted ISO-8601 UTC dates, and each type keeps its own fields and body content (TC-003, TC-232, TC-241, TC-243, TC-244).
- [ ] A common front-matter field or its default is declared once in the shared definition and takes effect for all three backlog types, with no duplicate declaration of the seven common fields in the per-type parsers.
- [ ] Unknown front-matter keys stay ignored and are preserved exactly as stored on every write (TC-239).
- [ ] The task parser imports its criteria and description helpers from the shared backlog body module and the re-export-only task body module is absent.
- [ ] The TECH-031, TECH-007 and TECH-010 sections describing general front-matter keys, engine-owned keys and built-in attributes still match the implemented code after the change; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
