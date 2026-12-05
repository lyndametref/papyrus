---
id: TASK-005
title: "Reject decision-type changes that break the decision folder layout"
created_date: '2026-12-04T20:53:21Z'
updated_date: '2026-12-05T06:17:23Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-004.001
  - TECH-006
  - TECH-030
  - TECH-002
  - TC-219
  - TC-220
  - TC-221
  - TC-222
status: Done
assignee: []
milestone: MS-002
dependencies:
  - TASK-004
ordinal: 2
documentation: []
type: null
---

## Description
# Reject decision-type changes that break the decision folder layout

## Goal

Make configuration loading accept only decision-type sets that keep every existing decision in the folder layout its type implies, and reject the rest without moving a file.

## Product context

A maintainer can edit `decision_types` safely: a change that would orphan or misplace existing decisions is refused before any command runs, while a harmless change is accepted. This turns the decision-type rules into observable configuration validity instead of edit intent.

## Scope

- Discover managed decision files under the decision root and its type subfolders.
- Validate the decision corpus against the configured decision types on every configuration load.
- With exactly one configured type, require decisions at the decision root.
- With two or more configured types, require each decision in its type's configured directory.
- Reject a decision whose identifier prefix matches no configured decision type.
- Reject invalid decision-type slugs.
- Keep the repair surfaces tolerant: `config list` still prints an invalid configuration.

## Out of scope

- Decision create, edit, status, archive, and delete commands.
- Moving or rewriting decision files.
- `config set` of a decision-type prefix; that write is delivered by the scalar-set task and reuses this validation.
- Document-type corpus validation and `check` diagnostics.

## Requirements

- A type change is accepted only when the resulting configuration places every existing decision record in the folder layout it implies.
- Adding a second type while a decision remains at the decision root is rejected with a validation outcome and moves no file.
- Removing a configured type that still has decisions is rejected and moves no file; removing an empty type is accepted.
- Changing the prefix of a type that still has decisions is rejected and moves no file.
- A decision-type slug follows the document-type character and reserved-name rules.
- The repair surfaces still load an invalid configuration.

## Technical specification

- Folder layout: with exactly one configured type, decisions sit at the decision root; with two or more, each sits in its type's configured directory.
- A decision type exists if and only if the configuration declares it.
- The decision-type slug is the command name and follows the document-type character and reserved-name rules.
- A decision's type is derived from its identifier prefix.
- A rejected type change produces a validation outcome and moves no file.
- `config get|set|unset|list`, `init --force`, and `check` remain available for repair.

## Test cases

- TC-219: valid decision-type slugs are accepted; invalid characters, a leading hyphen, and reserved names are rejected with validation outcomes naming the decision_types entry.
- TC-220: adding a third type to a project with two configured types and decisions in their subfolders succeeds, and no existing decision moves.
- TC-221: adding a second type while a decision remains at the decision root is rejected; the repair surfaces still work and no file moves.
- TC-222: removing a configured type that still has decisions is rejected and every decision file keeps its path and content.

## Vertical slice

- Schema: no record schema change; reads the decision folder layout and identifier prefixes.
- API: decision-corpus validation invoked by the configuration loader.
- UI: N/A; the outcome is a configuration validation result consumed by CLI commands.
- Tests: unit tests for each layout case and CLI integration tests for load rejection and repair-surface tolerance.
- Other affected surface: minimal decision-file discovery used only for validation.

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
- [ ] With exactly one configured decision type, a decision file at the decision root validates and a decision file under a subfolder is rejected with a validation outcome and exit code 4.
- [ ] With two or more configured decision types, a decision file in its type's configured directory validates and a decision file at the decision root is rejected.
- [ ] Adding a second type while a decision remains at the decision root is rejected, config list still prints the effective configuration, and no file is created or moved.
- [ ] Adding a third type while existing decisions sit in their type directories is accepted and no existing decision file changes path.
- [ ] Removing a configured type that still has decisions is rejected and no decision file moves.
- [ ] Removing an empty configured type is accepted.
- [ ] A decision whose identifier prefix matches no configured decision type is rejected with a validation outcome.
- [ ] A decision-type slug that violates the document-type character or reserved-name rules is rejected with a validation outcome naming the decision_types entry.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
