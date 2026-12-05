---
id: TASK-009
title: "Set the slots list value"
created_date: '2026-12-04T20:54:02Z'
updated_date: '2026-12-05T10:28:23Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-007.002
  - TECH-030
  - TECH-006
  - TC-190
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-007
ordinal: 6
documentation: []
type: null
---

## Description
# Set the slots list value

## Goal

Complete the `config set` value shapes by storing `slots` as a YAML flow sequence from a comma-separated argument, while refusing comma-separated `statuses` and `fields`.

## Product context

A maintainer can set the extra list columns for a document type with one command and see the same ordered list on the next read. List shapes that are not comma-separated cannot be corrupted by passing comma-separated text.

## Scope

- Detect a list-valued selector for `slots`.
- Split the value on commas with no escape form.
- Store the result as a YAML flow sequence with the same values in the same order.
- Reject an empty value instead of writing an empty list.
- Refuse comma-separated values for `statuses` and `fields`.
- Validate the resulting configuration before writing.

## Out of scope

- Setting `statuses` or `fields` through the configuration file edit path.
- Editing list values on records.
- Folder relocation.
- Full `check` diagnostics.

## Requirements

- The only comma-separated list key is `slots`.
- `slots` accepts a comma-separated value and stores it as a flow sequence with the same values in the same order.
- A comma is always a separator and has no escape form.
- An empty value for a comma-separated key is rejected.
- The task `statuses` and a document type's `statuses` are lists of name-and-verb pairs and are never written from a comma-separated value.
- `fields` and the role field sequences are never written from a comma-separated value.

## Technical specification

- A scalar key is parsed as a YAML scalar.
- A list-valued key accepts a comma-separated value and is written as a YAML flow sequence with the same values in the same order.
- The only comma-separated list key is `slots`.
- The task `statuses` and a document type's `statuses` are edited in the configuration file and are never written from a comma-separated value.
- `fields` and the role field sequences are never written from a comma-separated value.
- A comma is always a separator and has no escape form.
- An empty value for a comma-separated key is rejected instead of written.

## Test cases

- TC-190: setting `document_types.widget.slots` to `status,labels` stores a flow sequence read back as status and labels in that order; an empty value is refused with exit code 4 and leaves the list unchanged; a comma-separated `statuses` value is refused.

## Vertical slice

- Schema: YAML source document containing a flow sequence for `slots`.
- API: list-value parser and selector classification for `slots`, `statuses`, and `fields`.
- UI: `papyrus config set` with the list value shape; N/A for browser views.
- Tests: unit tests for splitting, ordering, empty values, and refusal of non-list shapes; CLI integration test for the flow-sequence round trip.
- Other affected surface: JSON outcome output.

## Prefactoring

none

## Blocked by

- TASK-007 — Set and persist scalar configuration values

## Verification evidence

- Build:
- Automated tests:
- Integration or end-to-end tests:
- Lint and static checks:
- Manual verification, when required:

## Acceptance Criteria
- [ ] config set document_types.widget.slots status,labels stores a YAML flow sequence containing status and labels in that order, and the value reads back in the same order.
- [ ] An empty value for the slots list is refused with one validation outcome and exit code 4, and the stored list is unchanged.
- [ ] config set document_types.widget.statuses draft,review is refused because a statuses pair list is never written from a comma-separated value.
- [ ] config set document_types.widget.fields content,meta is refused because a fields sequence is never written from a comma-separated value.
- [ ] A comma is always a separator in a list value and has no escape form.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
