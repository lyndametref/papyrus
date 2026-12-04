---
id: TECH-008
title: Seed
created_date: '2026-11-27T20:35:37Z'
updated_date: '2026-11-29T19:48:50Z'
labels: []
references:
  - REQ-001.006
  - REQ-004.001
  - REQ-005.016
  - REQ-007.002
  - TECH-006
  - TECH-007
  - TECH-029
  - TECH-030
status: verified
---
# TECH-008 Seed

## Description
Defines the Seed as a compile-time configuration of the system: one configuration file in the source tree, embedded in the shared core library at build time and carried into both front ends, supplying the document-type and the decision-type family. Covers the file's location, embedding, shape, validation, and `init` usage. Record behavior is specified elsewhere; the Seed is data.

## File and embedding

- The Seed is `apps/libs/core/seed/papyrus.config.yml`, a configuration document in the shape of `papyrus.config.yml`.
- `apps/libs/core/src/seed.rs` embeds the file with `include_str!` and exposes it as `SEED_CONFIG`; the shared core library carries it into both front ends.
- No seed file is read at runtime, and no path, environment variable, or project file replaces the embedded copy.
- The file is the only Seed source and also serves as the example configuration.
- Changing the Seed is a source change that requires a rebuild.
- The build validates the Seed as a configuration document; a Seed that fails validation fails the build (REQ-007.002, REQ-004.001).

## Shape

- The file has one top-level mapping.
- `document_types` is the document-type Seed; `decision_types` is the decision-type Seed.
- There is no `enabled` key: presence in a map is the only switch.
- `statuses` values are name-and-verb pairs; `active` and `archived` are implicit and are not declared.
- Field items declare `key`, `heading`, `kind`, `required`, and presentation keys; sequence position is order.

### Top-level keys

| Key                  | Value                                               |
| -------------------- | --------------------------------------------------- |
| `project_name`       | `papyrus`                                           |
| `task_prefix`        | `TASK`                                              |
| `milestone_prefix`   | `MS`                                                |
| `release_prefix`     | `REL`                                               |
| `id_padding`         | `3`                                                 |
| `backlog_directory`  | `backlog/`                                          |
| `decision_directory` | `decisions/`                                        |
| `doc_directory`      | `docs/`                                             |
| `statuses`           | `ToDo`/`todo`, `In-Progress`/`start`, `Done`/`done` |
| `default_status`     | `ToDo`                                              |

`project_name` is replaced by the `<NAME>` argument during `init`; the Seed value is the example value.

## Document types

| Slug              | Model            | Prefix | Directory                      | Declared statuses                                                                            | Default  |
| ----------------- | ---------------- | ------ | ------------------------------ | -------------------------------------------------------------------------------------------- | -------- |
| `audit`           | simple-record    | AUD    | `audits/`                      | `issued`/`issue`, `approved`/`approve`                                                       | `active` |
| `glossary`        | simple-record    | GLO    | `domain-model/glossary/`       | `draft`/`draft`, `verified`/`verify`                                                         | `active` |
| `nfr`             | simple-record    | NFR    | `requirements/non-functional/` | `draft`/`draft`, `verified`/`verify`                                                         | `active` |
| `req`             | simple-record    | REQ    | `requirements/business/`       | `draft`/`draft`, `verified`/`verify`                                                         | `active` |
| `tech-spec`       | simple-record    | TECH   | `specs/`                       | `draft`/`draft`, `verified`/`verify`                                                         | `active` |
| `test-case`       | simple-record    | TC     | `test-cases/`                  | `draft`/`draft`, `verified`/`verify`                                                         | `active` |
| `ui-mockup`       | formatted-record | MOCK   | `specifications/ui/mockups/`   | none                                                                                         | `draft`  |
| `release-reports` | simple-record    | RELR   | `release-reports/`             | `draft`/`draft`, `issued`/`issue`                                                            | `draft`  |
| `request`         | simple-record    | RE     | `requests/`                    | `open`/`open`, `parked`/`park`, `in-progress`/`start`, `closed`/`close`, `rejected`/`reject` | `open`   |

A document-type entry carries its model, field sequence, identifier prefix, directory, custom workflow statuses as name-and-verb pairs, list slots, and field defaults. Criticality is not part of the file: it is a requirement attribute of the built-in type, not a configuration key. The entry order is the navigation order.

### Record names

| Slug              | `record_name`              | `plural`                    |
| ----------------- | -------------------------- | --------------------------- |
| `audit`           | Audit                      | Audits                      |
| `glossary`        | Glossary Entry             | Glossary Entries            |
| `nfr`             | Non-Functional Requirement | Non-Functional Requirements |
| `req`             | Requirement                | Requirements                |
| `tech-spec`       | Technical Specification    | Technical Specifications    |
| `test-case`       | Test Case                  | Test Cases                  |
| `ui-mockup`       | UI Mockup                  | UI Mockups                  |
| `release-reports` | Release Report             | Release Reports             |
| `request`         | Request                    | Requests                    |

## Field sequences

A type whose entry omits `fields` declares the default optional multiline `content` field stored directly in the body without a heading: `audit`, `tech-spec`, `test-case`, `release-reports`, and `request`. `ui-mockup` declares `fields: []` as required by the formatted-record model.

### `glossary`

| Key          | Heading    | Kind      | Required |
| ------------ | ---------- | --------- | -------- |
| `definition` | Definition | multiline | yes      |

### `nfr`

| Key                   | Heading             | Kind      | Required |
| --------------------- | ------------------- | --------- | -------- |
| `description`         | Description         | multiline | yes      |
| `rationale`           | Rationale           | multiline | yes      |
| `verification_method` | Verification Method | multiline | yes      |

### `req`

| Key                   | Heading             | Kind      | Required | Restriction |
| --------------------- | ------------------- | --------- | -------- | ----------- |
| `user_story`          | User Story          | multiline | yes      |             |
| `description`         | Description         | multiline | yes      |             |
| `acceptance_criteria` | Acceptance Criteria | list      | yes      |             |
| `open_questions`      | Open Questions      | multiline | no       |             |

## Decision types

| Slug  | Prefix | Directory |
| ----- | ------ | --------- |
| `adr` | ADR    | `adr`     |
| `bdr` | BDR    | `bdr`     |

Both entries use the shared fixed decision status vocabulary and declare no statuses of their own (REQ-004.001, REQ-004.002). A decision-type entry declares no criticality and no status list.

## Init lifecycle

- `init` is the only command that reads the Seed.
- The walkthrough presents the Seed for selection during `init`.
- For each selected document or decision type, `init` prompts for the prefix and the storage directory, using the file's values as the defaults.
- A selected entry is written into the project configuration fully expanded; an unselected entry is not written at all.
- A run without an interactive terminal writes every entry with the file's prefixes and directories and without prompting.
- `init` never copies the Seed file as-is; it writes the selected entries into the project configuration.
- After `init` the Seed is irrelevant: no command, view, search, validation, or default resolution reads it.
- The project configuration is then the only source of document and decision types, and a type exists if and only if the configuration declares it.
- There is no `enabled` key: presence in the configuration is the only switch, and removing an entry removes the type.

## Runtime boundary

- The shared core library carries the Seed, statically linked into both front-end binaries; the project tree does not.
- No command writes the Seed back, and no command regenerates it from a project configuration.
- The Seed is fixed for the life of a binary; two projects initialized by the same binary start from the same Seed.
