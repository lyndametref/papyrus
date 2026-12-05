---
id: TECH-033
title: "Record Lists"
created_date: '2026-11-27T20:35:45Z'
updated_date: '2026-12-05T20:19:32Z'
labels: []
references:
  - REQ-002.002
  - REQ-004.003
  - REQ-005.017
  - REQ-001.002
  - REQ-001.004
  - REQ-002.007
status: verified
---
# TECH-033 Record Lists

## Description
Covers console list output for the three record categories: document types, the built-in backlog types, and decision types. Console single-record views are a separate specification; browser lists, layout, and chrome are also separate.

## Shared rules

- A list shows one line per record. Each category section defines its row content, and a row always starts with the identifier and the title.
- Archived records appear in no list.
- Plain text is the default output and `--json` carries the values without console formatting.

## Document lists

- Each line shows the identifier, the title, and the labels.
- A `grouped-record` list shows its group records and their members merged into one sequence, in group order and then member order within each group.
- Console lists do not render declared slots; slots are a browser column.

## Task list

- `papyrus task list` prints one line per task and honours the global `--json` option.
- Filters: status, milestone, release, label, assignee, and free text.
- A release filter includes the tasks whose milestone belongs to that release.
- Filters combine with one another.
- `--limit` caps the number of lines.
- `--sort <field>` orders the lines by the named field.
- `--watch` keeps the list open and refreshes it when records change.
- Task list rows show the identifier, the title, and the labels, and show no created or updated date.

## Task readiness

- `--ready` restricts the task list to unfinished tasks whose every `blocked_by` value is in the final task status.
- A task is unfinished when its status is not the final task status. The final task status is the last status declared in the configured task status list (TECH-006).
- Readiness is derived at read time from the stored `blocked_by` values and is never stored as a field.
- It fails closed: a `blocked_by` value that is missing, unknown, non-task, self-referential, part of a cycle, or not in the final status blocks its dependent task.
- An archived dependency counts as resolved only when it is in the final status.
- `references` never affects readiness.
- `--ready` combines with the other documented task-list filters.

## Milestone and release lists

- `papyrus milestone list` and `papyrus release list` print one line per record and honour the global `--json` option.
- `papyrus milestone list` accepts `--ready`; `papyrus release list` accepts no filter beyond the global options.
- Milestone and release list rows show the identifier, the title, and the labels, and show no created or updated date.

## Milestone readiness

- `--ready` restricts the milestone list to open milestones that have at least one non-final task.
- A milestone is ready when every non-final task assigned to it is either ready under the task-readiness rule or has every `blocked_by` value that is not in the final status assigned to the same milestone.
- A milestone with no task, and a milestone whose tasks are all final, is excluded.
- Archived milestones are excluded.
- A missing, unknown, non-task, self-referential, or cyclic `blocked_by` value fails closed and makes its task not ready.
- `references` never affects milestone readiness.

## Decision lists

- `papyrus <slug> list` lists the decisions of that type, one line per record.
- A line shows the identifier, the title, the labels, the type, the status, the creation date, and the update date.
- Archived decisions are excluded, and a cross-type listing is provided by search, not by a shared command.
