---
id: TASK-015
title: "Restrict the task list to ready tasks"
created_date: '2026-12-05T20:42:48Z'
updated_date: '2026-12-05T22:56:32Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-002.007
  - REQ-001.002
  - REQ-005.010
  - TECH-006
  - TECH-033
  - TC-228
  - TC-252
  - TC-253
  - TC-254
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-013
ordinal: 5
documentation: []
type: null
---

## Description
# Restrict the task list to ready tasks

## Goal

A contributor can list only the unfinished tasks whose dependencies are all complete, so the next actionable work is visible.

## Product context

REQ-002.002 and REQ-002.007 define readiness from `blocked_by` and the configured final task status. This task adds the read-time derivation and the `--ready` filter to the task list.

## Scope

- Add `--ready` to `task list`.
- Derive readiness at read time from stored `blocked_by` values and the last configured task status.
- Treat every invalid dependency value as blocking.
- Resolve an archived dependency only when it is in the final status.
- Combine `--ready` with the existing task-list filters.

## Out of scope

- Milestone readiness.
- Writing, storing, or caching a readiness field.
- Changes to `blocked_by` validation on create and edit.
- Any record mutation or schema change.

## Requirements

- `--ready` restricts the task list to unfinished tasks whose every `blocked_by` value is in the final configured task status (REQ-002.002).
- A task is unfinished when its status differs from the final configured task status, which is the last entry of the configured task status list (REQ-002.002, REQ-001.002).
- A missing, unknown, non-task, self-referential, cyclic, or non-final `blocked_by` value blocks its dependent task (REQ-002.002).
- An archived dependency counts as resolved only when it is in the final status (REQ-002.002).
- Readiness is derived at read time and is not stored (REQ-002.002).
- `references` never affects readiness (REQ-002.002, REQ-005.010).
- `--ready` combines with the other documented task-list filters (REQ-002.002).

## Technical specification

- TECH-033 Task readiness defines the unfinished test, the final status source, read-time derivation, fail-closed values, archived dependencies, and reference independence.
- TECH-006 Lifecycles defines the final task status as the last declared status and defines an unfinished task.
- TECH-033 Task list defines filter combination and the JSON/plain-text list behavior.
- TECH-010 Task defines `blocked_by` as the only task ordering relationship and `references` as association only.

## Test cases

- TC-228: with Done as the final status, TASK-002 (blocked by a Done task) and TASK-003 (reference only) are listed, TASK-004 (blocked by a non-Done task) is not, and references do not affect readiness.
- TC-252: missing, unknown, non-task, self-referential, and cyclic `blocked_by` values all fail closed.
- TC-253: a custom status list uses its last entry, an archived dependency in the final status resolves, an archived dependency in a non-final status does not, and no readiness field is stored.
- TC-254: `--ready --label alpha` lists only the ready alpha task, and `--ready --status ToDo` lists the ready ToDo tasks.

## Vertical slice

- Schema: N/A; readiness is derived and never stored.
- API: readiness resolver over task records plus the `task list --ready` filter.
- UI: the filtered console list in plain text and JSON.
- Tests: integration tests for TC-228, TC-252, TC-253, and TC-254.
- Other affected surface: command help for `task list --ready`.

## Prefactoring

The configurable status list and final-status rule from the configuration model are reused; the static task list path delivered by TASK-013 is extended.

## Blocked by

- TASK-013 — List tasks with filters, limit, and sort

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: task readiness integration tests covering TC-228, TC-252, TC-253, and TC-254
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: create a dependency chain, complete the blocker, and observe the dependent task enter and leave the ready list

## Acceptance Criteria
- [ ] The ready option restricts the task list to unfinished tasks whose every blocked_by value is a task in the final configured task status.
- [ ] A task is unfinished when its status differs from the final task status, which is the last entry of the configured task status list.
- [ ] A blocked_by value that is missing, unknown, non-task, self-referential, or part of a cycle blocks its dependent task.
- [ ] An archived dependency counts as resolved only when it is in the final status.
- [ ] Readiness is derived when the list is read, and no task record stores a readiness field.
- [ ] References never affect task readiness.
- [ ] The ready option combines with the status and label filters, and a task with no blocked_by and a non-final status is ready.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
