---
id: TASK-014
title: "Refresh the task list while watching"
created_date: '2026-12-05T20:42:35Z'
updated_date: '2026-12-05T22:35:26Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - TECH-033
  - TC-249
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-013
ordinal: 4
documentation: []
type: null
---

## Description
# Refresh the task list while watching

## Goal

A contributor can keep a task list open and see newly matching tasks appear without rerunning the command.

## Product context

REQ-002.002 defines `--watch` so a task list can stay current while work proceeds. This task adds the live refresh behavior on top of the static task list.

## Scope

- Add `--watch` to `task list`.
- Keep the list open and refresh it when task records change.
- Preserve the current filters, limit, sort, row content, and output mode across refreshes.

## Out of scope

- Readiness rules, milestone readiness, and release lists.
- New filters or row fields.
- Any write, record mutation, or schema change.
- Browser live updates.

## Requirements

- `--watch` keeps the task list open and refreshes it when records change (REQ-002.002).
- The watched list remains a task list with the documented row content and filters (TECH-033).

## Technical specification

- TECH-033 Task list: `--watch` keeps the list open and refreshes it when records change.
- TECH-033 shared rules: one line per record, identifier and title first, no archived records, plain text by default and JSON under the global option.
- The refresh path reads records again; it does not write or cache a derived state.

## Test cases

- TC-249: with the list open under `--watch`, creating TASK-002 makes it appear without rerunning the command.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: `task list --watch` refresh loop.
- UI: the console list repainted on change.
- Tests: integration test for TC-249.
- Other affected surface: command help for `task list --watch`.

## Prefactoring

The static task list path delivered by TASK-013 is reused.

## Blocked by

- TASK-013 — List tasks with filters, limit, and sort

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: a watch test that creates a task and observes it appear in TC-249 style
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: open the watched list, create a task in another terminal, and observe the refresh

## Acceptance Criteria
- [ ] The watch option keeps the task list open instead of exiting after the first render.
- [ ] When a new task is created while the watched list remains open, the list refreshes without the user rerunning the command and the new task appears.
- [ ] The watched list keeps the documented task row content and any active filters, limit, and sort.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
