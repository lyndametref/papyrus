---
id: TASK-008
title: "Unset configuration values and restore defaults"
created_date: '2026-12-04T20:53:53Z'
updated_date: '2026-12-05T09:57:10Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-007.002
  - TECH-030
  - TECH-006
  - TC-116
  - TC-109
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-007
ordinal: 5
documentation: []
type: null
---

## Description
# Unset configuration values and restore defaults

## Goal

Deliver `papyrus config unset <selector>` for scalars and collections so a removed key falls back to its declared default without leaving a null placeholder behind.

## Product context

A maintainer can undo a customization and return to the model-level or built-in default with one command. Document-type statuses revert to no custom statuses, slots revert to empty, and task statuses revert to the built-in pair list.

## Scope

- Add the `unset` verb to the `config` command family.
- Remove a scalar key so its declared default applies.
- Remove a collection key so the collection default applies.
- Apply the model-level default to a document type, never a built-in table value.
- Apply the built-in task status pairs to the task family.
- Validate the resulting configuration before writing and preserve unknown attributes.
- Honour the global `--json` option.

## Out of scope

- Folder relocation and folder-key removal.
- Adding or removing document types or fields.
- Setting values; delivered by the scalar-set and slots tasks.
- Full `check` diagnostics.

## Requirements

- `config unset` of a scalar removes the key so its default applies again.
- `config unset` of a collection (`statuses`, `slots`) removes it so the collection default applies.
- For a document type the default is the model-level default, never a value from a built-in table.
- An invalid result is refused with a validation outcome and nothing is written.

## Technical specification

- `config unset` of a scalar removes the key so that its default applies again.
- `config unset` of a flat collection, `slots`, removes it so that the collection default applies.
- `config unset` of `statuses` removes the pair list so that the model-level default applies: no custom statuses for a document type, and the built-in task status pairs for the task family.
- For a document type, the applied default is the model-level default, never a value from a built-in table.
- A configuration change is validated as the resulting configuration before it is written, and an invalid value is refused with nothing written.

## Test cases

- TC-116: unsetting a widget entry's `statuses` restores the model-level default of no custom statuses, leaves `active` as the only workflow status, and offers no status verb.
- TC-109: an absent collection takes the model default while a declared empty collection stays empty.

## Vertical slice

- Schema: source-preserving configuration document that keeps unknown attributes and key order.
- API: unset operation that removes keys and re-runs validation.
- UI: `papyrus config unset`; N/A for browser views.
- Tests: unit tests for scalar and collection removal; CLI integration tests for restored defaults and refused invalid results.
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
- [ ] config unset of a scalar key removes it so its declared default applies, and config list shows the default value afterwards.
- [ ] config unset document_types.widget.statuses removes the pair list so the widget type has no custom statuses and active is its only workflow status.
- [ ] config unset of the task statuses removes the list so the built-in task status pairs apply again.
- [ ] config unset of slots removes the list so the empty collection default applies.
- [ ] config unset validates the resulting configuration and refuses an invalid result with exit code 4 while leaving the file unchanged.
- [ ] A successful unset preserves every unknown attribute and every untouched key.
- [ ] config unset accepts exactly one selector, and an unresolvable selector is rejected with a validation outcome.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
