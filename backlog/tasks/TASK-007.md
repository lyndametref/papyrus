---
id: TASK-007
title: "Set and persist scalar configuration values"
created_date: '2026-12-04T20:53:44Z'
updated_date: '2026-12-05T09:28:11Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-007.002
  - NFR-002.002
  - NFR-004.001
  - TECH-030
  - TECH-006
  - TECH-034
  - TC-114
  - TC-115
  - TC-223
  - TC-051
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-005
  - TASK-006
ordinal: 4
documentation: []
type: null
---

## Description
# Set and persist scalar configuration values

## Goal

Deliver `papyrus config set <selector> <value>` for scalar leaves, with validation of the resulting configuration, preservation of unknown and untouched keys, and no partial writes.

## Product context

A maintainer can change one declared setting and know that either the file contains exactly that change plus the untouched text, or the file is unchanged and a diagnostic explains why. The decision-type prefix rule is enforced from the decision corpus, not from edit intent.

## Scope

- Add the `set` verb to the `config` command family.
- Resolve the target leaf with the shared selector resolver.
- Parse a scalar value as a YAML scalar.
- Validate the resulting configuration before writing.
- Preserve unknown attributes and untouched keys in the configuration document.
- Write atomically; an invalid result or a write failure leaves the original file intact.
- Enforce the decision-type prefix rule through the corpus validation.
- Honour the global `--json` option.

## Out of scope

- Folder relocation for `backlog_directory`, `decision_directory`, `doc_directory`, or a document type's `directory`; delivered by the folder-relocation task.
- The `slots` comma-separated list value; delivered by the slots task.
- `config unset`; delivered by the unset task.
- Adding or removing document types or fields.
- Writing `statuses` or `fields` from a scalar value.

## Requirements

- `config set` changes a declared entry and validates the resulting configuration before writing it.
- A scalar key is parsed as a YAML scalar, and a comma inside a scalar is part of it.
- Adding or removing a document type, and adding, removing, or reordering a field, is a configuration file edit.
- An unknown attribute is accepted, ignored with one warning, and survives a write.
- An invalid value is refused with a validation outcome and nothing is written.
- Changing the prefix of a decision type that still has decisions is rejected and moves no file.

## Technical specification

- `config set` builds the resulting configuration, validates it, and writes only if it is valid. An invalid result is refused and the file is unchanged.
- A scalar value is persisted as a YAML scalar; a comma inside a scalar is part of the value.
- The task `statuses` and a document type's `statuses` are lists of name-and-verb pairs and are never written from a comma-separated value.
- `fields` and the role field sequences are never written from a comma-separated value.
- The effective configuration is the file's values plus the declared default for every key the file does not declare.
- A configuration change is validated as the resulting configuration before it is written.
- Configuration values are sanitized before use; a rejected value produces a validation outcome and nothing is written.

## Test cases

- TC-114: setting `document_types.widget.record_name` materializes only that key, writes no other entry or key, and leaves the omitted attributes at their model defaults.
- TC-115: setting `id_padding` to 99 is refused with one validation outcome, exit code 4, a diagnostic naming the range 1 to 6, and an unchanged file.
- TC-223: changing a decision-type prefix while a decision still exists is refused with exit code 4, an unchanged configuration file, and an unchanged decision file.
- TC-051: a single-line metadata value containing an embedded newline is rejected rather than written.

## Vertical slice

- Schema: source-preserving configuration document that keeps unknown attributes and key order.
- API: scalar value parser, validated write path, and decision-prefix corpus check.
- UI: `papyrus config set`; N/A for browser views.
- Tests: unit tests for scalar parsing, preservation, and validation; CLI integration tests for the accepted and refused writes.
- Other affected surface: atomic file replacement and JSON outcome output.

## Prefactoring

none

## Blocked by

- TASK-005 — Reject decision-type changes that break the decision folder layout
- TASK-006 — Read one configuration leaf by selector

## Verification evidence

- Build:
- Automated tests:
- Integration or end-to-end tests:
- Lint and static checks:
- Manual verification, when required:

## Acceptance Criteria
- [ ] config set document_types.widget.record_name Term adds only the record_name key to the widget entry, writes no other entry or key, and leaves the entry's other omitted attributes at their model-level defaults.
- [ ] config set id_padding 99 is refused with one validation outcome and exit code 4, the diagnostic names id_padding and the permitted range 1 to 6, and the configuration file is unchanged.
- [ ] A scalar value is parsed and persisted as a YAML scalar, and a comma inside a scalar is part of the value.
- [ ] config set decision_types.dtest.prefix DTSX is refused with one validation outcome and exit code 4 while the decision type still has decisions, the configuration file is unchanged, and no decision file moves or changes.
- [ ] A successful write preserves every unknown attribute and every untouched key in the configuration file.
- [ ] A write that would produce an invalid configuration is refused with exit code 4 and writes nothing.
- [ ] config set accepts exactly one selector, and a rejected selector value produces a validation outcome without a write.
- [ ] The global --json option reports the set outcome as machine-readable JSON.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
