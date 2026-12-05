---
id: TECH-017
title: "Browser Backlog Board"
created_date: '2026-11-27T20:35:39Z'
updated_date: '2026-12-05T20:33:26Z'
labels: []
references:
  - REQ-006.013
  - REQ-002.002
status: verified
---
# TECH-017 Browser Backlog Board

## Description
Covers the browser Backlog board: board assembly, readiness-based ordering, status-change submission, progressive drag enhancement, cleanup execution, and failure rendering. Routes and server-side rendering are separate specifications. The board's content, readiness rules, ordering rules, markers, and cleanup rules are specified by REQ-006.013 and REQ-002.002; visual layout is specified by the UI specification.

## Board assembly
- Status columns are the configured task statuses in configured order; the board adds no other column. A task whose stored status is not configured is not rendered on the board and stays visible in the task list and record view.
- A task whose milestone is absent or unresolved renders in the expandable `Tasks without a milestone` section after the milestone and release groups.
- Milestones assigned to a release render under that release; the no-release group renders before the first release.
- The first milestone that has a non-archived task starts expanded; every other milestone section starts collapsed.
- A card carries the `POST /records/{id}` form for its status control, and the drag script reuses that form; no drag-specific endpoint or payload exists.
- Cards are ordered by ascending task identifier within a status column.

## Ordering computation
- Each render computes milestone readiness under REQ-002.002. A milestone is ready when it is open, has at least one non-final task, and every non-final task assigned to it is either ready under the task-readiness rule or has every `blocked_by` value that is not in the final status assigned to the same milestone.
- A milestone with no task, a milestone whose tasks are all final, an archived milestone, and a milestone with a failing `blocked_by` value is not ready.
- Milestones are ordered with ready milestones first, then non-ready milestones, each by milestone identifier ascending. The same rule applies inside a release group and in the no-release group.
- Releases are ordered by release identifier ascending. Release readiness does not affect release order.
- Task readiness is derived from the stored `blocked_by` values. A task whose `blocked_by` value is missing, unknown, non-task, self-referential, part of a cycle, or not in the final status is not ready.
- The computation uses the record set of one request; changing a task status, a `blocked_by` value, or a milestone assignment changes the order on the next render.
- `references` never affects milestone readiness, task readiness, or board order.

## Status change
- Without JavaScript, a card offers a `POST /records/{id}` form containing a select over the configured task statuses and a `Change status` submit control.
- Dragging a card is a progressive enhancement that submits the same change to the same target; there is no separate drag endpoint.
- The change uses the shared single-record write path and its version token. A conflict or validation failure writes nothing and re-renders the board with an alert carrying `role="alert"` above the groups; the card stays in its stored column.
- The board holds no staging state; a successful change is read back from the record on the next render.

## Cleanup execution
- `Clean up all` opens a server-rendered confirmation region below the milestone heading; the region is not a dialog, overlay, or script-driven prompt.
- The confirmation submits, and the cancel control is a plain link that performs no write.
- On confirmation each affected task is archived individually; the operation is not a transaction, a failure is reported for that task, the remaining tasks are still archived, and failed tasks stay on the board.
- A column with no affected task still opens the confirmation region but renders no confirm form, only the cancel link.
- A failed cleanup re-renders with an alert above the release groups that states the archived count out of the total, names the milestone, and lists each failed identifier with its message; successful tasks are absent from the re-read board.
- The cancel link returns to the board with the milestone expanded and performs no write.
- A closed milestone's cleanup archives that milestone; a released release's cleanup archives each closed milestone one at a time and never the release itself.
- Cleanup introduces no new write path, no batch transaction, and no command-line equivalent.

## Markers
- Lifecycle markers are rendered server-side from the stored status; no script derives or changes them.

## Constraints
- Every board function works without JavaScript; drag is the only enhancement.
- The board issues no outbound network request.
