---
id: TASK-011
title: "View a task with its full metadata and acceptance criteria"
created_date: '2026-12-05T20:41:50Z'
updated_date: '2026-12-05T21:25:44Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-002.001
  - REQ-002.007
  - REQ-005.010
  - TECH-009
  - TECH-010
  - TECH-032
  - TC-003
  - TC-235
  - TC-241
  - TC-242
  - TC-245
  - REQ-001.004
status: Done
assignee: []
milestone: MS-003
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# View a task with its full metadata and acceptance criteria

## Goal

A contributor can inspect one task from the console and obtain either the complete record or only its numbered acceptance criteria.

## Product context

REQ-002.002 makes the task the only backlog record with an identifier shorthand and defines the acceptance-criteria projection shared with milestones. After this task, a contributor can read every stored task attribute without opening the Markdown file.

## Scope

- Add the `task view <ID>` command and the `papyrus task <ID>` shorthand.
- Render the task identifier, title, status, description, numbered acceptance criteria, milestone, assignees, labels, references, `blocked_by` values, and both dates.
- Render plain text by default and JSON under the global `--json` option.
- Add the `--ac` projection in plain text and JSON.
- Read tasks from the active task folder, and resolve an archived task when the identifier names one.
- Reject `papyrus milestone <ID>` and `papyrus release <ID>` as usage errors.

## Out of scope

- Creating, editing, archiving, restoring, or deleting tasks.
- Task listing, readiness, or watch behavior.
- Milestone and release views.
- Any write to a record or any change to stored schema.

## Requirements

- `papyrus task view <ID>` shows the identifier, title, status, description, acceptance criteria, milestone, assignees, labels, references, blocked-by dependencies, and the created and updated dates (REQ-002.002).
- `papyrus task <ID>` shows the same task and the identifier shorthand exists for tasks only (REQ-002.002).
- `papyrus task view <ID> --ac` shows the identifier, title, and numbered acceptance criteria, suppresses the remaining metadata including dates, lists one criterion per line in plain text, and emits an object with `id`, `title`, and the criteria array under `--json` (REQ-002.002).
- An archived task remains viewable and is not editable (REQ-002.001).
- `blocked_by` is the task-only dependency list, and `references` implies no dependency (REQ-002.007, REQ-005.010).
- Unknown or unconfigured record identifiers are not viewable; an archived record is viewable (TECH-032 shared rules).

## Technical specification

- TECH-032 Task view defines every rendered field, the `--ac` projection, and the plain-text and JSON shapes.
- TECH-009 Identifier shorthand defines `papyrus task <ID>` and excludes milestone and release shorthands.
- TECH-010 Task defines the stored task attributes and the numbered `- #n` acceptance-criteria body form.
- TECH-032 shared rules require `--json` to carry values without console formatting and `--no-color` to leave content readable.
- Exit codes follow REQ-001.004: a usage error is 2 and a missing record is 3.
- Unknown task front-matter keys are ignored and never interpreted (REQ-005.010).

## Test cases

- TC-241: both `task view TASK-001` and `task TASK-001` show every documented field and are identical.
- TC-242: milestone and release identifiers are rejected as usage errors with exit code 2.
- TC-245: `--ac` plain text shows only identifier, title, and numbered criteria; `--ac --json` is an object with `id`, `title`, and the criteria array.
- TC-235: the task view shows `blocked_by` and the numbered criteria.
- TC-003: tasks with `@`-prefixed assignees parse and retain title, status, assignee, milestone, labels, and `blocked_by`.

## Vertical slice

- Schema: N/A; no stored attribute changes and unknown front-matter keys stay untouched.
- API: task view command, task identifier shorthand, backlog record loading, and the shared plains/JSON view renderer.
- UI: the console view and the `--ac` projection.
- Tests: integration tests for TC-241, TC-242, TC-245, TC-235, and TC-003.
- Other affected surface: command help for `task view` and `task`.

## Prefactoring

none

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: task view integration tests covering TC-241, TC-242, TC-245, TC-235, and TC-003
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: view a task with every attribute populated, with `--ac`, and with `--json`

## Acceptance Criteria
- [ ] papyrus task view <ID> displays the identifier, title, status, description, acceptance criteria, milestone, assignees, labels, references, blocked_by values, and the created and updated dates.
- [ ] papyrus task <ID> produces output identical to papyrus task view <ID>.
- [ ] papyrus milestone <ID> and papyrus release <ID> are rejected as usage errors with exit code 2 and display no record.
- [ ] papyrus task view <ID> --ac prints the identifier and title followed by the numbered criteria one per line and suppresses every other field, including the dates.
- [ ] papyrus task view <ID> --ac --json prints an object carrying id, title, and the numbered criteria as an array.
- [ ] The task view shows blocked_by values and the numbered acceptance criteria.
- [ ] An archived task remains viewable with its stored status.
- [ ] A task whose front matter carries @-prefixed assignees parses without defaulting, and the view reports the stored title, status, assignee, milestone, labels, and blocked_by.
- [ ] Under --json, the full task view carries the record values without console formatting.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
