---
id: TASK-012
title: "View a milestone and a release with their documented fields"
created_date: '2026-12-05T20:42:03Z'
updated_date: '2026-12-05T21:53:44Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-002.002
  - REQ-002.005
  - REQ-002.006
  - REQ-002.008
  - REQ-005.010
  - TECH-009
  - TECH-010
  - TECH-032
  - TC-022
  - TC-235
  - TC-243
  - TC-244
  - TC-245
  - REQ-001.004
status: Done
assignee: []
milestone: MS-003
dependencies:
  - TASK-011
ordinal: 2
documentation: []
type: null
---

## Description
# View a milestone and a release with their documented fields

## Goal

A contributor can inspect one milestone or one release from the console, including the milestone goal list and the acceptance-criteria projection.

## Product context

REQ-002.002 defines the milestone and release views used to inspect delivery records. Milestones also expose the `implement` goal list from REQ-002.008 and the `--ac` projection shared with tasks.

## Scope

- Add `milestone view <ID>` and `release view <ID>`.
- Render the milestone identifier, title, status, description, assigned release, numbered acceptance criteria, `implement` list, labels, references, and both dates.
- Render the release identifier, title, status, description, labels, references, and both dates.
- Render plain text by default and JSON under the global `--json` option.
- Add the milestone `--ac` projection in plain text and JSON.
- Resolve an archived milestone or release when its identifier names one.

## Out of scope

- Creating, editing, closing, reopening, archiving, or deleting milestones and releases.
- Milestone and release lists and milestone readiness.
- Task views, task lists, and any task behavior.
- Any write to a record or any change to stored schema.

## Requirements

- A milestone view shows the identifier, title, status, description, assigned release, acceptance criteria, implement list, labels, references, and the created and updated dates (REQ-002.002).
- A milestone `--ac` view shows the identifier, title, and numbered criteria, suppresses the remaining metadata including dates, lists one criterion per line in plain text, and emits an object with `id`, `title`, and the criteria array under `--json` (REQ-002.002).
- A release view shows the identifier, title, status, description, labels, references, and the created and updated dates (REQ-002.002).
- An archived milestone and an archived release remain viewable and are not editable (REQ-002.005, REQ-002.006).
- The milestone view shows `implement`, and lists do not show it (REQ-002.008).
- `references` is association only and does not affect any view (REQ-005.010).
- An unknown or unconfigured record identifier is not viewable; an archived record is viewable (TECH-032 shared rules).

## Technical specification

- TECH-032 Milestone view and Release view define every rendered field and the milestone `--ac` projection in plain text and JSON.
- TECH-009 defines fixed `view` verbs on the milestone and release families and confirms no identifier shorthand exists for them.
- TECH-010 Milestone and Release define the stored attributes, including `implement` and the numbered `- #n` acceptance criteria.
- TECH-032 shared rules require `--json` to carry values without console formatting and `--no-color` to leave content readable.
- Exit codes follow REQ-001.004: a usage error is 2 and a missing record is 3.
- Unknown front-matter keys are ignored and never interpreted (REQ-005.010).

## Test cases

- TC-243: the milestone view shows identifier, title, status, description, assigned release, acceptance criteria, implement list, labels, references, and dates.
- TC-244: the release view shows identifier, title, status, description, labels, references, and dates.
- TC-245: `--ac` plain text shows only identifier, title, and numbered criteria; `--ac --json` is an object with `id`, `title`, and the criteria array.
- TC-235: the milestone view shows `implement` and the numbered criteria, and the milestone list row does not show `implement`.
- TC-022: an archived milestone is viewable with its stored status.

## Vertical slice

- Schema: N/A; no stored attribute changes.
- API: milestone and release view commands plus the acceptance-criteria projection.
- UI: the console milestone and release views.
- Tests: integration tests for TC-243, TC-244, TC-245, TC-235, and TC-022.
- Other affected surface: command help for `milestone view` and `release view`.

## Prefactoring

The shared record-loading and view-rendering path delivered by TASK-011 is reused rather than duplicated.

## Blocked by

- TASK-011 — View a task with its full metadata and acceptance criteria

## Verification evidence

- Build: cargo build --workspace
- Automated tests: cargo test --workspace
- Integration or end-to-end tests: milestone and release view integration tests covering TC-243, TC-244, TC-245, TC-235, and TC-022
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: view a milestone with an implement value and criteria, view a release, and view both under --json

## Acceptance Criteria
- [ ] papyrus milestone view <ID> displays the identifier, title, status, description, assigned release, acceptance criteria, implement list, labels, references, and the created and updated dates.
- [ ] papyrus milestone view <ID> --ac prints the identifier and title followed by the numbered criteria one per line and suppresses every other field, including the dates.
- [ ] papyrus milestone view <ID> --ac --json prints an object carrying id, title, and the numbered criteria as an array.
- [ ] papyrus release view <ID> displays the identifier, title, status, description, labels, references, and the created and updated dates.
- [ ] An archived milestone and an archived release remain viewable with their stored statuses.
- [ ] The milestone view shows implement values and the numbered acceptance criteria.
- [ ] Under --json, the milestone and release views carry the record values without console formatting.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
