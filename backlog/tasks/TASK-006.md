---
id: TASK-006
title: "Read one configuration leaf by selector"
created_date: '2026-12-04T20:53:31Z'
updated_date: '2026-12-05T08:58:53Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-007.002
  - TECH-030
  - TECH-006
  - TC-117
  - TC-191
  - TC-224
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-004
ordinal: 3
documentation: []
type: null
---

## Description
# Read one configuration leaf by selector

## Goal

Deliver `papyrus config get <selector>` with the full selector grammar, including keyed and indexed field selectors and a validation outcome for every selector that does not resolve to one leaf.

## Product context

A maintainer can read one effective setting directly without scanning the whole listing, and can use either the field key or its zero-based position to address the same field property. Integrations can read the value as JSON.

## Scope

- Add the `get` verb to the `config` command family.
- Parse and resolve dotted selector paths for global keys, task statuses, document-type leaves, and decision-type leaves.
- Resolve `fields[<key>]` and `fields[<index>]` to the same field element.
- Reject an unknown key, a keyed selector that matches no unique field, and an out-of-range index with one validation outcome.
- Reject an all-digit field key during configuration validation, so the keyed and indexed selector forms cannot collide.
- Enforce exactly one selector.
- Honour the global `--json` option.

## Out of scope

- Writing any configuration value.
- Listing the full configuration.
- Adding or removing document types or fields.
- Folder movement.

## Requirements

- `papyrus config get <selector>` prints one leaf's effective value.
- `config get` accepts exactly one selector.
- A document-type leaf is addressed with dotted notation beneath `document_types.<slug>`.
- A field sequence element resolves both by key and by zero-based index to the same element.
- A field key that is all digits is invalid configuration and is rejected at load.
- A selector that does not resolve to a leaf is rejected with a validation outcome.

## Technical specification

- A document-type leaf is addressed as `document_types.<slug>.<path>`.
- A field sequence element is addressed by key, for example `document_types.<slug>.<role>.fields[<key>].heading`, or by zero-based index, for example `document_types.<slug>.<role>.fields[<index>].required`.
- A decision-type leaf is addressed as `decision_types.<slug>.<path>`, where `<path>` is `prefix` or `directory`.
- `<key>` is any non-numeric key the type declares; no field key is reserved by the selector grammar.
- An all-digit field key is rejected at configuration load, so `fields[<n>]` is always a zero-based index and the keyed and indexed forms cannot collide.
- The key form and the index form resolve to the same element.
- A selector that does not resolve to a leaf is rejected with a validation outcome. This covers an unknown key, a keyed selector matching no unique field, and an out-of-range index.
- `config get` of a selector that does not resolve to a leaf is a validation outcome with exit code 4.

## Test cases

- TC-117: an unknown field key and an out-of-range index are each rejected with one validation outcome, exit code 4, and a diagnostic naming the selector path while printing no value.
- TC-191: a keyed and an indexed selector for the same field print the same heading value and address the same effective leaf.
- TC-224: an all-digit field key is rejected with a validation outcome that names the field key.

## Vertical slice

- Schema: N/A; reads the effective configuration model from the loader.
- API: selector parser and resolver shared by `get` and later `set` and `unset`.
- UI: `papyrus config get`; N/A for browser views.
- Tests: unit tests for selector grammar and resolution; CLI integration tests for values, keyed/indexed equivalence, and rejection outcomes.
- Other affected surface: JSON output for the selected value.

## Prefactoring

none

## Blocked by

- TASK-004 — Load the effective configuration and list it

## Verification evidence

- Build:
- Automated tests:
- Integration or end-to-end tests:
- Lint and static checks:
- Manual verification, when required:

## Acceptance Criteria
- [ ] config get prints the effective value of a global key, a task status leaf, a document-type leaf, and a decision-type prefix or directory.
- [ ] A document-type leaf is addressed as document_types.<slug>.<path>, including nested group and member blocks and the fields sequence.
- [ ] document_types.<slug>.<role>.fields[<key>].heading and document_types.<slug>.<role>.fields[<index>].heading resolve to the same element and print the same value.
- [ ] A selector that does not resolve to a leaf, including an unknown key, a keyed selector matching no unique field, and an out-of-range index, is rejected with a validation outcome and exit code 4, names the selector path, and prints no value.
- [ ] config get accepts exactly one selector; zero selectors or more than one are usage errors with exit code 2.
- [ ] The global --json option emits the selected value as machine-readable JSON.
- [ ] A configuration declaring an all-digit field key is rejected with a validation outcome and exit code 4, so an all-digit selector is always a zero-based index.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
