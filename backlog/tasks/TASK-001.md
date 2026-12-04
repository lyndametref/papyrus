---
id: TASK-001
title: "Initialize a project unattended from the compiled Seed"
created_date: '2026-12-04T15:14:34Z'
updated_date: '2026-12-04T16:49:23Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.001
  - REQ-001.006
  - REQ-005.016
  - REQ-007.002
  - NFR-004.001
  - NFR-004.002
  - NFR-002.002
  - TECH-029
  - TECH-008
  - TECH-002
  - TECH-006
  - TECH-030
  - TECH-004
  - TECH-034
  - TC-199
  - TC-201
  - TC-118
  - TC-212
  - TC-020
  - TC-049
  - TC-050
  - ADR-001
  - GLO-013
status: Done
assignee: []
milestone: MS-001
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# Initialize a project unattended from the compiled Seed

## Goal

`papyrus init NAME` creates a complete, valid Papyrus project in one unattended run, in the current directory or a `--dir` target, from the Seed compiled into the shared core library.

## Product context

A project maintainer can initialize a project without a terminal. The result is a project directory with the backlog and documentation stores plus a `papyrus.config.yml` that declares every built-in document and decision type, fully expanded, and validates as a whole.

## Scope

- Resolve the project directory from `--dir`, then `PAPYRUS_DIR`, then the working directory, and create the target directory when absent.
- Embed `apps/libs/core/seed/papyrus.config.yml` in `papyrus-core` with `include_str!` and validate it as a configuration document during the build.
- On the non-interactive path, select every Seed document type and every Seed decision type and expand each entry with its model, field sequence, status pairs, slots, field defaults, prefix, and directory.
- Assemble the complete configuration with `project_name` set to the NAME argument and the Seed values for every other key.
- Validate the assembled configuration before any filesystem change; write nothing when validation fails.
- Create the backlog root with `tasks/`, `milestones/`, and `releases/`; the document root and each selected document type's directory; the decision root only when a decision type is selected.
- Write only `papyrus.config.yml`, as UTF-8 YAML, using create-or-reuse semantics for directories.
- Detect an existing `papyrus.config.yml`: without `--force` return the conflict outcome; with `--force` replace the file in full.

## Out of scope

- The interactive checklist and the prefix and folder prompts; these are the next two tasks.
- `papyrus config`, `papyrus check`, record commands, search, help, version, and the browser.
- Archive and deprecated folders, which appear on first use.
- Adding, removing, or renaming a configured type after init.
- Any new CLI flag, environment variable, configuration key, or runtime seed file.

## Requirements

- REQ-001.001: init in the current directory or `--dir`, creating an absent directory; record the project name; create the backlog store, documentation structure, and configuration; succeed in a non-empty directory without modifying any pre-existing file other than the configuration; conflict without `--force`; full replacement with `--force`; generated configuration validates.
- REQ-001.006: the Seed is read from the configuration file compiled into the shared core library, and a run without an interactive terminal writes every Seed entry of both families with the default prefixes and folders without prompting.
- REQ-005.016: the Seed has a document-type and a decision-type family, is one source-tree configuration file compiled into core at build time, and a selected entry is written fully expanded while an unselected entry is omitted.
- REQ-007.002 (init-facing): `papyrus init` writes the selected Seed entries fully expanded; the configuration is the only source of types after init; the generated configuration is validated before it is written.
- NFR-004.001: the configuration is UTF-8 YAML and every persisted file is UTF-8 text with no binary content.
- NFR-004.002: init stays inside the project directory except to create the project directory itself.
- NFR-002.002: the project name and every supplied path are sanitized, and an invalid value is rejected without silently cleaning or writing it.

## Technical specification

- TECH-029 initialization sequence: resolve context, require the NAME argument, check the existing configuration and `--force` before creating anything, build the selection, expand the Seed, validate the whole configuration, then create directories and write the file.
- TECH-029 generated layout: backlog root with `tasks/`, `milestones/`, and `releases/`; document root and every selected type directory; decision root only when a decision type is selected; `decision_directory` written even with none; no `archive/` or `deprecated/` folder.
- TECH-029 write behaviour: the only file created or replaced is `papyrus.config.yml`; `--force` merges nothing from the previous file.
- TECH-008 file and embedding: `apps/libs/core/seed/papyrus.config.yml`, embedded by `apps/libs/core/src/seed.rs` as `SEED_CONFIG`; build validates the Seed; no runtime seed file.
- TECH-008 shape and init lifecycle: top-level keys, document types, record names, field sequences, and decision types are data in the Seed; a non-interactive run writes every entry with the file's prefixes and directories.
- TECH-002 project and configuration context: `--dir`, then `PAPYRUS_DIR`, then the working directory; `papyrus init` runs without an existing configuration.
- TECH-006 fail-closed validation: reporting every diagnostic in one deterministic pass and never writing a partially valid configuration.
- TECH-030 configuration file format: one top-level YAML mapping with `project_name`, `id_padding`, `backlog_directory`, `decision_directory`, `doc_directory`, `document_types`, and `decision_types`.
- TECH-034 sanitization: `init` sanitizes the project name and every supplied path before path resolution or writing.

## Test cases

- TC-199: init in an empty directory creates the stores and configuration, the configuration validates, a second run without `--force` conflicts and writes nothing, and `--force` replaces the configuration completely.
- TC-201 (non-interactive half): a run without an interactive terminal writes every Seed entry of both families with the default prefixes and folders.
- TC-118: `init --force` replaces an invalid configuration with the generated configuration.
- TC-212: every file Papyrus writes is UTF-8 text and the configuration is UTF-8 YAML.
- TC-020: a project-directory boundary failure produces a runtime failure with no partial result.
- TC-049 and TC-050: user-supplied values that cannot be sanitized are rejected with the validation outcome and write nothing.

## Vertical slice

- Schema: configuration document model, Seed configuration file, expanded document-type and decision-type entries, and generated YAML serialization.
- API: `papyrus init NAME` command handler with `--dir`, `--force`, and the standard conflict, validation, and runtime outcomes; core initialization function that returns the generated configuration and planned layout.
- UI: N/A - this task is the unattended path and uses no terminal presentation.
- Tests: unit tests for Seed embedding, expansion, configuration validation, and sanitization; integration tests that invoke the binary in temporary project directories for TC-199, TC-201, TC-118, and TC-212.
- Other affected surface: filesystem creation of the backlog, document, and decision directories; build-time Seed validation.

## Prefactoring

None. The `apps/` workspace and the three manifests already exist per ADR-001; this task adds the first runnable CLI and core source files.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: `cargo build --workspace` and `cargo test --workspace` from `apps/`.
- Automated tests: unit tests for Seed expansion and configuration validation; binary tests for the init scenarios.
- Integration or end-to-end tests: run the built `papyrus` binary in fresh directories for empty, non-empty, existing-configuration, and `--force` cases.
- Lint and static checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` from `apps/`.
- Manual verification, when required: run `papyrus init` in a scratch directory under `./.tmp/` and inspect the generated tree and `papyrus.config.yml`.

## Acceptance Criteria
- [ ] #1 papyrus init NAME in an empty directory exits 0, stores NAME as project_name in papyrus.config.yml, and creates the backlog task, milestone, and release folders plus the document root.
- [ ] #2 papyrus --dir PATH init NAME creates PATH when absent and initializes the project inside it, and init writes outside the project directory only to create that directory.
- [ ] #3 A run without an interactive terminal writes every Seed document-type and decision-type entry fully expanded with the Seed prefixes and directories, without prompting.
- [ ] #4 The generated configuration is validated as a whole before any write; a validation failure exits with the validation outcome and creates no directory and no configuration file.
- [ ] #5 When papyrus.config.yml already exists and --force is absent, init exits with the conflict outcome 4 and changes no file.
- [ ] #6 With --force, init replaces papyrus.config.yml completely with the generated configuration and preserves no value from the previous file.
- [ ] #7 Init succeeds in a non-empty directory, and no pre-existing file other than papyrus.config.yml is modified.
- [ ] #8 The decision root is created only when at least one decision type is selected; the decision_directory key is always written and no archive folder is created.
- [ ] #9 The written configuration is UTF-8 YAML and every file init writes is UTF-8 text with no binary content.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
