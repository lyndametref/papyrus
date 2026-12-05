---
id: TASK-013
title: "List tasks with filters, limit, and sort"
created_date: '2026-12-05T20:42:27Z'
updated_date: '2026-12-05T22:28:43Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-001.004
  - TECH-033
  - TECH-010
  - TC-003
  - TC-004
  - TC-246
  - TC-247
  - TC-248
  - TC-250
  - TECH-002
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-011
ordinal: 3
documentation: []
type: null
---

## Description
# List tasks with filters, limit, and sort

## Goal

A contributor can list tasks in plain text or JSON and narrow the list by status, milestone, release, label, assignee, free text, row count, and sort field.

## Product context

REQ-002.002 is the main discovery surface for planned work. After this task, a contributor can find the tasks that matter without opening each record, and can scope the list to a milestone or a release.

## Scope

- Add `task list` with plain-text rows and JSON output under the global `--json` option.
- Render one row per task containing the identifier, title, and labels, with no dates.
- Add the status, milestone, release, label, assignee, and free-text filters and allow them to combine.
- Resolve a release filter through the milestones assigned to that release.
- Add `--limit` and `--sort <field>`.
- Exclude archived tasks from every list.

## Out of scope

- Task readiness and `--ready`.
- `--watch` and live refresh.
- Milestone and release lists.
- Any write, archive, status change, or schema change.
- Browser list presentation.

## Requirements

- `papyrus task list` prints tasks as plain text by default and honours the global `--json` option (REQ-002.002, REQ-001.004).
- It filters by status, milestone, release, label, assignee, and free text, and a release filter includes the tasks whose milestone belongs to that release (REQ-002.002).
- Filters combine with one another (REQ-002.002).
- `--limit` caps the number of rows and `--sort <field>` orders them by the named field (REQ-002.002).
- Task list rows do not show created or updated dates (REQ-002.002).
- Archived tasks appear in no list (TECH-033 shared rules).

## Technical specification

- TECH-033 Task list defines the row content, the filters, the release-to-milestone rule, filter combination, `--limit`, `--sort`, and the JSON behavior.
- TECH-033 shared rules require one line per record, rows beginning with the identifier and title, plain text by default, JSON values without console formatting, and no archived records.
- TECH-010 Task defines the stored label, assignee, milestone, title, and status attributes the filters read.
- Global `--json`, `--no-color`, `--dir`, and `--config` follow REQ-001.004 and TECH-002.
- Exit codes follow REQ-001.004: an invalid option value is a usage error (2).

## Test cases

- TC-246: plain text lists one line per task and JSON carries the same tasks.
- TC-247: each filter restricts the results, a release filter includes tasks on milestones assigned to the release, and `--milestone MS-001 --label <label>` restricts to both.
- TC-248: `--limit 2` returns at most two rows and `--sort title` orders by title.
- TC-250: task rows show neither the created nor the updated date.
- TC-003: `task list` shows each task's real title rather than its identifier.
- TC-004: `task list` and `task list --milestone <milestone-id>` include tasks with `@`-prefixed assignees and retain their parsed title and assignee.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: `task list` command, filter parsing, release-to-milestone resolution, limit, sort, and shared list rendering.
- UI: console task rows in plain text and JSON.
- Tests: integration tests for TC-246, TC-247, TC-248, TC-250, TC-003, and TC-004.
- Other affected surface: command help for `task list`.

## Prefactoring

The backlog record loading and the plains/JSON renderer delivered by TASK-011 are reused.

## Blocked by

- TASK-011 — View a task with its full metadata and acceptance criteria

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: task list integration tests covering TC-246, TC-247, TC-248, TC-250, TC-003, and TC-004
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: list tasks under every filter, combine two filters, cap the rows, sort by a field, and repeat under --json

## Acceptance Criteria
- [ ] papyrus task list prints one line per task in plain text by default and the same tasks in machine-readable form under --json.
- [ ] Each task-list row shows the identifier, the title, and the labels, and shows no created or updated date.
- [ ] Each documented filter (status, milestone, release, label, assignee, and free text) restricts the results to matching tasks.
- [ ] A release filter includes the tasks whose milestone belongs to that release.
- [ ] Multiple filters combine and restrict the result to tasks matching every supplied filter.
- [ ] The limit option caps the number of rows and the sort option orders the rows by the named field.
- [ ] Archived tasks appear in no task list row.
- [ ] Tasks with @-prefixed assignees are listed with their parsed title and assignee, and the milestone filter includes them.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
