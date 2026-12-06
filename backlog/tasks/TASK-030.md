---
id: TASK-030
title: "Make the CLI pseudo-terminal tests independent of TERM and startup timing"
created_date: '2026-12-06T17:02:46Z'
updated_date: '2026-12-06T19:27:37Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.006
  - REQ-001.004
  - NFR-003.001
  - NFR-001.003
  - TECH-023
  - TECH-029
  - TC-196
  - TC-197
  - TC-199
  - TC-201
status: Done
assignee: []
milestone: MS-006
dependencies: []
ordinal: 4
documentation: []
type: null
---

## Description
# Make the CLI pseudo-terminal tests independent of TERM and startup timing

## Goal

CLI pseudo-terminal tests pass regardless of the inherited TERM value and without a fixed input delay, while the documented init terminal behavior stays unchanged.

## Product context

The PTY harness inherits TERM and sends its first key after a fixed 150 ms delay. In an environment without TERM=xterm, three CLI tests failed: a selector interrupt returned exit code 130 where the test expected 1, and two process-success assertions failed. With TERM=xterm all tests passed. The fix belongs in the harness, not in the selector.

## Scope

- Set a supported TERM value on the PTY child in the CLI test harness.
- Replace the fixed startup delay with a bounded wait for the selector's first frame before sending input.
- Keep the assertion that selector Ctrl-C uses exit code 1 and prompt Ctrl-C uses shell status 130.
- Leave the production terminal-detection, degraded-path and interrupt rules unchanged.

## Out of scope

- Changing TERM detection, the alternate-screen guard, stty arguments, or key handling in the application.
- Adding a new CLI flag, environment variable, or dev dependency.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-001.006: the walkthrough uses a full-screen checklist, prompts prefixes and folders, and writes the selected entries; a non-interactive run writes every entry.
- REQ-001.004: common CLI controls and outcomes, including exit codes and validation outcomes.
- NFR-003.001: the application is implemented in Rust and built with Cargo.
- NFR-001.003: the interface operates without external networking.

## Technical specification

- TECH-023 Detection: the selector runs only with both streams as terminals and degrades when TERM is dumb; no other TERM inspection is performed.
- TECH-023 Interrupt: selector Ctrl-C maps to exit code 1, while Ctrl-C in a canonical prompt terminates by signal with shell status 130.
- TECH-023 Test seams: KeySource, TerminalMode, SizeSource and pure render are the deterministic test points.
- TECH-029 Project Initialization: init writes the project structure and configuration.

## Test cases

- TC-196: Ctrl-C in the full-screen selector exits 1 and restores the terminal.
- TC-197: Ctrl-C in a canonical prompt terminates by signal with status 130.
- TC-199: init creates the stores and configuration and refuses an existing configuration without --force.
- TC-201: the walkthrough writes selected Seed entries and a non-interactive run writes every entry.

## Vertical slice

- Schema: N/A — no stored format changes.
- API: N/A — no production interface changes.
- UI: N/A — the rendered selector is unchanged.
- Tests: PTY child setup, bounded first-frame wait, and the three full-screen test assertions.
- Other affected surface: none.

## Prefactoring

none.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace --locked from apps/.
- Automated tests: cargo test --workspace --locked -p papyrus-cli from apps/ with TERM unset, TERM=dumb and TERM=xterm.
- Integration or end-to-end tests: full-screen selector interrupt, selection write, and checklist write through the PTY harness.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: run the CLI tests in a shell that exports no TERM.

## Acceptance Criteria
- [ ] Ctrl-C in the full-screen selector exits 1 with the message interrupted, restores the terminal and writes no configuration and no directory (TC-196).
- [ ] Ctrl-C in a canonical prefix or folder prompt terminates the process by signal with shell status 130 and writes no configuration (TC-197).
- [ ] The walkthrough writes only selected Seed entries and a non-interactive run writes every entry of both families (TC-199, TC-201).
- [ ] The PTY harness sets a supported TERM on the child and waits a bounded amount for the selector's first frame before sending the first key, so the three full-screen tests pass with TERM unset, TERM=dumb and TERM=xterm.
- [ ] The TECH-023 sections on detection, interrupt and test seams and the TECH-029 init flow still match the implemented code after the harness change; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
