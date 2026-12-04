---
id: TASK-003
title: "Prompt for init prefixes and folders"
created_date: '2026-12-04T15:15:48Z'
updated_date: '2026-12-04T18:26:01Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.001
  - REQ-001.006
  - REQ-005.016
  - REQ-007.002
  - NFR-002.002
  - TECH-029
  - TECH-008
  - TECH-030
  - TECH-034
  - TC-201
  - TC-197
  - ADR-001
  - GLO-013
status: Done
assignee: []
milestone: MS-001
dependencies:
  - TASK-002
  - TASK-001
ordinal: 3
documentation: []
type: null
---

## Description
# Prompt for init prefixes and folders

## Goal

After the record-type checklist, the interactive init prompts for each selected type's prefix and storage folder and for each shared root, applies the answers to the generated configuration, and writes a valid project configuration that matches the prompt state.

## Product context

A project maintainer can choose the identifier prefixes and folders their project uses instead of accepting every Seed default. Empty answers accept the shown defaults, invalid answers are corrected before the write, and a successful run leaves a configuration whose selected types carry the prompted values.

## Scope

- After the checklist confirms a selection, prompt in canonical terminal mode for every selected decision type and every selected document type.
- Prompt order is the prefix and then the storage folder for each selected type, followed by the shared roots `backlog_directory`, `decision_directory`, and `doc_directory`, each once.
- Show the Seed value as the default in brackets; empty input accepts the default.
- Reject an invalid prefix or folder, re-prompt, and include a hint that names the default.
- Apply the prompted prefix and folder to the expanded entry and the prompted shared roots to the configuration assembly.
- Keep the canonical prompts out of the full-screen selector; the selector state carries into the prompts after confirmation.
- Validate the assembled configuration after the prompts and write nothing when validation fails.
- On Ctrl-C during a prompt, keep the kernel SIGINT disposition, leave the terminal canonical, and write nothing.

## Out of scope

- The full-screen checklist itself; it is the previous task.
- Changing the task, milestone, or release prefix from the canonical prompt beyond what TECH-029 specifies for the backlog families.
- Adding, removing, or renaming types after init.
- `papyrus config`, `papyrus check`, record commands, search, help, version, and the browser.
- Any new CLI flag, environment variable, or configuration key.

## Requirements

- REQ-001.001: init writes the generated configuration from the selected document types; with `--force` the file is replaced completely.
- REQ-001.006: for every selected decision and document type the walkthrough prompts the identifier prefix and the storage folder, and the shared roots are prompted once; prompts show their default in brackets and empty input accepts it; invalid input is rejected and re-prompted with a hint naming the default; one or more decision types may be selected; the written configuration matches the state shown when Enter was pressed; the generated configuration validates successfully.
- REQ-005.016: a selected entry is written fully expanded with its prefix and directory, and the compiled Seed supplies the defaults.
- REQ-007.002 (init-facing): the generated entry keeps the required `prefix` and `directory` values and is validated as part of the whole configuration.
- NFR-002.002: each prompted value is sanitized before use and an invalid value is rejected without silent cleaning or writing.
- TECH-023: the prefix and folder prompts stay canonical; Ctrl-C there keeps the kernel SIGINT disposition and terminates the process by signal.

## Technical specification

- TECH-029 prompt overrides: each selected type prompts for prefix and directory; each shared root prompts once; defaults come from the Seed; empty input accepts the default; invalid input is re-prompted with the default in the hint; prompts run line-based under canonical terminal mode after the list phase; typeahead after confirming the list feeds the first prompt.
- TECH-029 initialization sequence: after the prompts, assemble the configuration, validate it as a whole, then create directories and write the file; a failed validation leaves the existing configuration unchanged.
- TECH-029 write behaviour: `--force` replaces `papyrus.config.yml` in full and merges no value from the previous file.
- TECH-008 init lifecycle: `init` prompts for the prefix and storage directory of each selected document and decision type, using the Seed file's values as defaults, and never copies the Seed file as-is.
- TECH-008 shape: a selected entry carries its model, field sequence, custom status pairs, slots, field defaults, prefix, and directory; the shared top-level keys are written even when a family is empty.
- TECH-030 configuration file format: the written entries beneath `document_types` and `decision_types` follow the entry keys; the shared roots are top-level relative paths; the configuration is one YAML mapping.
- TECH-034 sanitization: `init` sanitizes the project name and every supplied path before use; a rejected value produces a validation outcome and writes nothing.
- TECH-023 interrupt: Ctrl-C arrives as `0x03` in the selector but the canonical prompt keeps the kernel disposition and the process terminates by signal; the application write path is never reached.

## Test cases

- TC-201 (interactive half): completing the walkthrough with one decision type and a subset of document types writes only those entries, each fully expanded with the prompted prefix and folder, and always writes the backlog families.
- TC-197: Ctrl-C in a canonical prefix or folder prompt terminates the process by signal, leaves the shell status at 130 as the signal convention, keeps the terminal canonical, and writes no configuration file.

## Vertical slice

- Schema: prompted prefix and directory values applied to the expanded Seed entries and shared-root values in the assembled configuration.
- API: init prompt phase between checklist confirmation and configuration assembly; canonical line reader with default-in-brackets rendering and re-prompt on invalid input.
- UI: canonical terminal prompts for selected prefixes, selected folders, and the three shared roots, with defaults and error hints.
- Tests: prompt-flow tests with scripted input for defaults, overrides, invalid-then-valid sequences, and the written configuration; a pty test for Ctrl-C during a prompt; binary tests verifying prompted values in the written YAML.
- Other affected surface: terminal mode remains canonical during prompts; no alternate screen or raw mode at this phase.

## Prefactoring

None beyond TASK-001 and TASK-002, which provide Seed expansion, configuration validation and writing, and the checklist selection.

## Blocked by

- TASK-001 — Initialize a project unattended from the compiled Seed
- TASK-002 — Select record types in the interactive init checklist

## Verification evidence

- Build: `cargo build --workspace` from `apps/`.
- Automated tests: prompt sequences for accepted defaults, overridden values, invalid prefix, invalid folder, and the assembled configuration.
- Integration or end-to-end tests: run the built binary under a pseudo-terminal, complete the checklist and prompts, and inspect the written `papyrus.config.yml`; send Ctrl-C during a prompt and confirm no write.
- Lint and static checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` from `apps/`.
- Manual verification, when required: run init in a scratch directory under `./.tmp/`, accept some defaults, override others, and compare the prompt state with the generated configuration.

## Acceptance Criteria
- [ ] For each selected decision and document type, init prompts for the prefix and then the storage folder, showing the Seed value in brackets; empty input accepts the default, and the prompted values replace the Seed values in the written entry.
- [ ] The shared roots backlog_directory, decision_directory, and doc_directory are each prompted once with their Seed default in brackets.
- [ ] An invalid prefix or folder is rejected and re-prompted with a hint naming the default, and no invalid value is written.
- [ ] The configuration written after the prompts matches the prompt state and validates successfully; a failed validation writes nothing.
- [ ] Ctrl-C in a prefix or folder prompt terminates the process by SIGINT, leaves the terminal canonical, and writes no configuration.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
