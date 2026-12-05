---
id: TASK-004
title: "Load the effective configuration and list it"
created_date: '2026-12-04T20:53:07Z'
updated_date: '2026-12-05T05:40:53Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.002
  - REQ-001.004
  - REQ-007.002
  - NFR-004.001
  - NFR-004.002
  - TECH-030
  - TECH-006
  - TECH-008
  - TECH-002
  - TC-172
  - TC-109
  - TC-103
  - TC-130
  - TC-118
  - TC-212
  - TC-200
status: Done
assignee: []
milestone: MS-002
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# Load the effective configuration and list it

## Goal

Deliver `papyrus config list`, backed by a shared effective-configuration loader that resolves every declared default, reports unknown attributes, and supports tolerant loading for the configuration repair surfaces.

## Product context

A maintainer can inspect every effective setting, including defaults that are not written in `papyrus.config.yml`, without opening the file. Every later `config` command reuses the same loader, so this task establishes the single source of effective values.

## Scope

- Parse the project configuration as UTF-8 YAML into the shared configuration model.
- Apply declared defaults for `id_padding`, `task_prefix`, `milestone_prefix`, `release_prefix`, `statuses`, and `default_status`.
- Apply model-level document-type defaults, including slug-derived `record_name` and plural, empty summary, slots, and field defaults, and the default optional multiline content field.
- Preserve the source document so unknown attributes survive later writes.
- Report each unknown attribute once as a warning and never as an error.
- Load in a tolerant mode for `config list`, and in a strict mode for commands that are not repair surfaces.
- Add the `config` command family with the `list` verb and honour the global `--json` option.

## Out of scope

- `config get`, `config set`, and `config unset`.
- Decision-type corpus validation, folder relocation, and `slots` value handling.
- Full `papyrus check` diagnostics.
- Any record, search, or browser command.

## Requirements

- `papyrus config list` prints the effective configuration with every default resolved, each leaf addressed by its selector path and field properties addressed by the key selector.
- An omitted attribute takes its model-level default, never a value from a built-in table.
- An unknown attribute is accepted, ignored with one warning, and is not an error.
- While the configuration is invalid, every command fails closed except the repair surfaces.
- The configuration file is UTF-8 YAML and stays inside the project directory.

## Technical specification

- The configuration file is one YAML mapping at the top level.
- The defined top-level keys are `project_name`, `task_prefix`, `milestone_prefix`, `release_prefix`, `id_padding`, `backlog_directory`, `decision_directory`, `doc_directory`, `statuses`, `default_status`, `document_types`, and `decision_types`.
- `project_name` and the three directory keys are required and have no default.
- `id_padding` defaults to 3; the prefixes default to `TASK`, `MS`, and `REL`; task `statuses` default to `ToDo`/`todo`, `In-Progress`/`start`, `Done`/`done`; `default_status` defaults to `ToDo`.
- `config list` prints one leaf per line: the selector path and its effective value.
- Order is global keys, task statuses, `document_types` entries in configuration order, then `decision_types` entries in configuration order.
- Within an entry, keys follow the configuration order, including nested role and field blocks.
- Every default is resolved, so a leaf omitted from the file still appears with its effective value.
- Unknown configuration, entry, and field-item attributes are accepted, ignored, and warned once at load.
- An invalid value of a known attribute fails closed: no non-repair command runs on a partially valid configuration.

## Test cases

- TC-172: a document type declaring no `record_name` and no `fields` lists the slug-derived name and the default multiline content field, with each leaf addressed by its selector path.
- TC-109: omitted collections take model defaults, a declared empty collection stays empty, and no Seed value fills an omitted attribute.
- TC-103 and TC-130: unknown document-type keys are ignored with one warning at the documented location and are not errors.
- TC-218: a decision-type entry is listed from its `prefix` and `directory` alone.
- TC-118: `config list` still prints the effective configuration while the configuration is invalid.
- TC-212: the configuration is UTF-8 text with no binary content.
- TC-200: project and configuration context resolution selects the expected configuration path.

## Vertical slice

- Schema: configuration source document and effective model with defaults and preserved unknown attributes.
- API: shared configuration loader with strict and tolerant modes.
- UI: `papyrus config list`; N/A for browser views.
- Tests: unit tests for defaults, unknown attributes, required keys, and list order; CLI integration tests for `config list` and tolerant loading.
- Other affected surface: startup dispatch gate for strict loading.

## Prefactoring

none

## Blocked by

- None (can start immediately)

## Verification evidence

- Build:
- Automated tests:
- Integration or end-to-end tests:
- Lint and static checks:
- Manual verification, when required:

## Acceptance Criteria
- [ ] papyrus config list prints one leaf per line with the selector path and the effective value, ordered global keys, task statuses, document types in configuration order, then decision types in configuration order.
- [ ] An omitted id_padding, task_prefix, milestone_prefix, release_prefix, statuses, or default_status resolves to its declared default.
- [ ] A document type that omits record_name, plural, summary, slots, field_defaults, and fields shows the slug-derived names, empty collections, and the default optional multiline content field, with no value taken from the Seed.
- [ ] Field properties are listed with the keyed field selector form, for example document_types.<slug>.<role>.fields[<key>].heading.
- [ ] A decision type entry lists decision_types.<slug>.prefix and decision_types.<slug>.directory in configuration order.
- [ ] An unknown attribute is accepted, ignored, reported with exactly one warning naming its location, and never causes an error.
- [ ] An absent project_name, backlog_directory, decision_directory, or doc_directory is an invalid configuration.
- [ ] config list loads an invalid configuration tolerantly and still prints the effective values.
- [ ] A non-repair command started with an invalid configuration fails closed with a validation outcome and exit code 4 before doing command work.
- [ ] The configuration file is read as UTF-8 YAML and config list writes nothing.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
