---
id: TASK-010
title: "Relocate folders atomically during config set"
created_date: '2026-12-04T20:54:14Z'
updated_date: '2026-12-05T10:41:56Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - NFR-004.002
  - NFR-002.002
  - TECH-030
  - TECH-006
  - TECH-002
  - TC-186
  - TC-188
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-007
ordinal: 7
documentation: []
type: null
---

## Description
# Relocate folders atomically during config set

## Goal

Make `papyrus config set` relocate the whole content of a changed folder during the command, atomically, so a failed move persists nothing and leaves both folders intact.

## Product context

A maintainer can rename or move a project folder through configuration without losing unmanaged files or subfolders. A destination conflict is reported before any file or configuration value changes.

## Scope

- Detect a change to a folder-valued key: a document type's `directory`, `backlog_directory`, `decision_directory`, or `doc_directory`.
- Move every file and subfolder from the original folder to the new one.
- Perform the move during the set command, as a move rather than a copy.
- Make the move atomic; on any failure, move nothing, keep both folders, and persist no value.
- Fall back to copy-then-remove for a cross-device move and report the move as non-atomic.
- Remove the source folder once empty on success.
- Keep every path inside the project directory.

## Out of scope

- Changing a document type's directory when the type has no folder yet.
- Migrating records between configured types.
- Adding or removing document types.
- Full `check` diagnostics.

## Requirements

- Changing a folder with `config set` moves the entire content of the original folder to the new one.
- The move happens during the `set` command and is a move rather than a copy.
- The move is atomic; if any entry cannot be moved, nothing is moved and the new value is not persisted.
- A failure reports a conflict and both folders keep their content.
- No command reads or writes a path outside the project directory.

## Technical specification

- The folder keys affected are a document type's `directory`, `backlog_directory`, `decision_directory`, and `doc_directory`.
- The move covers every file and subfolder, not only managed records.
- If any entry cannot be moved, for example because an entry with the same relative path exists at the destination, nothing is moved.
- On such a failure both folders keep their content, the new value is not persisted, and the outcome is a conflict.
- A cross-device move falls back to a copy-then-remove sequence and is reported as non-atomic when a single rename is impossible.
- On success the source folder is removed once empty.

## Test cases

- TC-188: changing a widget directory moves managed records and an unmanaged subfolder to the new path during the set command, the original folder no longer holds the moved content, and the new value is persisted.
- TC-186: when the destination already holds an entry with the same relative path, the command reports a conflict, persists no configuration change, and leaves both folders with their original content.

## Vertical slice

- Schema: folder-valued configuration keys and their project-relative paths.
- API: atomic folder relocation used by the set write path.
- UI: `papyrus config set` on a folder key; N/A for browser views.
- Tests: unit tests for move planning, conflict detection, and cleanup; CLI integration tests for the successful move and the conflicting move.
- Other affected surface: project-boundary checks for every source and destination path.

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
- [ ] config set of a document type's directory moves every file and subfolder from the original directory to the new one during the set command, and the original directory no longer holds the moved content.
- [ ] The move covers every file and subfolder of the original folder, not only managed records.
- [ ] The new directory value is persisted only after the move succeeds.
- [ ] When an entry with the same relative path exists at the destination, the command reports a conflict, persists no configuration change, and leaves both folders with their original content.
- [ ] The operation is a move rather than a copy, and a cross-device move falls back to copy-then-remove and is reported as non-atomic when a single rename is impossible.
- [ ] On success the source folder is removed once it is empty.
- [ ] The four folder keys are handled: a document type's directory, backlog_directory, decision_directory, and doc_directory.
- [ ] No moved path resolves outside the project directory.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
