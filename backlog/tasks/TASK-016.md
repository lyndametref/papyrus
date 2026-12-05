---
id: TASK-016
title: "List milestones with readiness"
created_date: '2026-12-05T20:43:01Z'
updated_date: '2026-12-05T23:10:28Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-002.005
  - REQ-002.007
  - REQ-002.008
  - REQ-001.002
  - TECH-006
  - TECH-033
  - TC-021
  - TC-229
  - TC-235
  - TC-250
  - TC-251
  - TC-255
  - TC-256
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-013
  - TASK-015
ordinal: 6
documentation: []
type: null
---

## Description
# List milestones with readiness

## Goal

A contributor can list milestones in plain text or JSON and restrict the list to milestones whose remaining tasks can be worked on, including tasks whose blockers sit in the same milestone.

## Product context

REQ-002.002 defines milestone listing and the same-milestone readiness exception. This task completes the milestone discovery surface used to choose the next delivery point.

## Scope

- Add `milestone list` with plain-text rows and JSON output under the global `--json` option.
- Render one row per milestone containing the identifier, title, and labels, with no dates and no `implement` list.
- Exclude archived milestones.
- Add `--ready` with task readiness, the same-milestone exception, and the documented exclusions.

## Out of scope

- Milestone views.
- Release lists.
- Changing milestone state, tasks, or dependencies.
- Any write or schema change.
- Browser Backlog board grouping and ordering (REQ-006.013).

## Requirements

- `papyrus milestone list` prints milestones as plain text or JSON and accepts `--ready` (REQ-002.002).
- Milestone list rows do not show created or updated dates (REQ-002.002).
- `--ready` selects open milestones with at least one non-final task whose every non-final task is ready under the task-readiness rule or has every non-final `blocked_by` value assigned to the same milestone (REQ-002.002).
- A milestone with no task and a milestone whose tasks are all final are excluded by `--ready` (REQ-002.002).
- Archived milestones are excluded by `--ready` and from the list (REQ-002.005).
- A missing, unknown, non-task, self-referential, or cyclic `blocked_by` value fails closed and makes the task not ready (REQ-002.002, REQ-002.007).
- `references` never affects milestone readiness (REQ-002.002).

## Technical specification

- TECH-033 Milestone readiness defines the non-final-task requirement, the task-readiness rule, the same-milestone exception, the exclusions, and reference independence.
- TECH-033 Milestone and release lists defines the row content, plain text and JSON, and `--ready` as the only milestone filter.
- TECH-033 Task readiness defines the readiness rule reused by milestones.
- TECH-006 Lifecycles defines open and closed milestones and the final task status.
- TECH-010 Milestone defines `implement` and confirms lists do not show it.

## Test cases

- TC-021: an archived milestone MS-006 is not listed and an open milestone MS-007 is listed; only open and closed milestones appear.
- TC-229: MS-001 is listed because its blocker belongs to the same milestone; MS-002, the empty MS-003, the closed MS-004, and the archived MS-005 are not listed.
- TC-251: `milestone list`, `milestone list --json`, and `milestone list --ready` succeed and honour their output and filter.
- TC-255: an open milestone whose tasks are all final is excluded and an open milestone with a ready non-final task is listed.
- TC-256: missing, non-task, and self-referential `blocked_by` values fail closed, while a reference to an outside task does not affect readiness.
- TC-235: the milestone list row does not show `implement`.
- TC-250: milestone rows show neither the created nor the updated date.

## Vertical slice

- Schema: N/A; readiness is derived and never stored.
- API: `milestone list`, readiness evaluation over tasks and milestones, and plain-text/JSON row rendering.
- UI: console milestone rows and the `--ready` filter.
- Tests: integration tests for TC-021, TC-229, TC-251, TC-255, TC-256, TC-235, and TC-250.
- Other affected surface: command help for `milestone list`.

## Prefactoring

The task readiness resolver delivered by TASK-015 and the list renderer delivered by TASK-013 are reused.

## Blocked by

- TASK-013 — List tasks with filters, limit, and sort
- TASK-015 — Restrict the task list to ready tasks

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: milestone list and readiness integration tests covering TC-021, TC-229, TC-251, TC-255, TC-256, TC-235, and TC-250
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: list milestones with and without --ready, including an empty milestone, an all-final milestone, and a same-milestone blocker case

## Acceptance Criteria
- [ ] papyrus milestone list prints one line per milestone in plain text by default and the same milestones in machine-readable form under --json.
- [ ] Each milestone-list row shows the identifier, the title, and the labels, shows no implement list, and shows no created or updated date.
- [ ] Archived milestones appear in no milestone list row.
- [ ] The ready option restricts the milestone list to open milestones that have at least one non-final task and whose every non-final task is ready or has all remaining non-final blocked_by values assigned to the same milestone.
- [ ] A milestone with no task and a milestone whose tasks are all final are excluded by the ready option.
- [ ] An archived milestone is excluded by the ready option.
- [ ] A missing, unknown, non-task, self-referential, or cyclic blocked_by value on a non-final task makes its milestone not ready.
- [ ] References never affect milestone readiness.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
