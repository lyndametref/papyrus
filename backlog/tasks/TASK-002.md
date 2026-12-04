---
id: TASK-002
title: "Select record types in the interactive init checklist"
created_date: '2026-12-04T15:15:19Z'
updated_date: '2026-12-04T17:53:55Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-001.001
  - REQ-001.006
  - REQ-005.016
  - NFR-002.002
  - TECH-029
  - TECH-008
  - TECH-023
  - TECH-002
  - TC-201
  - TC-196
  - ADR-001
  - GLO-013
status: Done
assignee: []
milestone: MS-001
dependencies:
  - TASK-001
ordinal: 2
documentation: []
type: null
---

## Description
# Select record types in the interactive init checklist

## Goal

An interactive `papyrus init NAME` presents the Seed record types as a full-screen checklist, lets the maintainer choose which decision and document types to configure, and writes only the selected types.

## Product context

A project maintainer running init in a terminal sees the offered record types, can move the cursor, toggle selections, select or clear all, read the key help, and confirm the selection. The project is then initialized with exactly those types, while the task, milestone, and release families are always present.

## Scope

- Detect an interactive run only when stdin and stdout are both terminals; degrade when `TERM` is `dumb`, `stty` fails, or the terminal is smaller than 18 rows and 60 columns.
- Present the Seed rows grouped under `Backlog`, `Decisions`, and `Documents`: task, milestone, release; every Seed decision type; every Seed document type.
- Render the title `Papyrus init` with the project name, a full-width rule, status line, table header, footer, selection markers, cursor marker, reverse video when colour is enabled, and ellipsis clipping.
- Implement the key set: `j` and down, `k` and up, space, `a`, `n`, Enter, `?`, Ctrl-D, and Ctrl-C; ignore other bytes and clamp navigation.
- Keep the three backlog rows selected and locked, with the cursor never entering them.
- Enter the alternate screen, hide and restore the cursor, capture and restore `stty` settings, and restore on Enter, end of input, Ctrl-C, I/O error, degrade, and `Drop`.
- Provide the help overlay, viewport scrolling for a list longer than the row area, and resize handling that degrades while preserving the selection.
- Provide the pure render function and the key-source, terminal-mode, and size-source seams.
- Confirm the current selection and write only the selected decision and document types, using the Seed prefixes and directories; always include the backlog families.
- Validate the assembled configuration before writing.

## Out of scope

- The canonical prefix and folder prompts; they are the next task.
- Modifying task, milestone, or release prefixes from the checklist; only the prompt task handles prefixes.
- Mouse input, partial diffing, signal handlers, terminfo lookup, Windows support, and `/dev/tty` probing.
- Record commands, config commands, check, search, help, version, and the browser.
- Any new CLI flag, environment variable, or configuration key.

## Requirements

- REQ-001.001: an interactive init must still produce the backlog store, documentation structure, and a valid `papyrus.config.yml`; the configuration contains the document types selected in the walkthrough.
- REQ-001.006: the walkthrough presents the offered record types as a checklist rendered with terminal formatting; the row under the cursor and every selection state are distinguishable; typed token input is not the selection mechanism; task, milestone, and release are always written and never highlighted or toggled; only selected decision and document types are written, each in full; end of input confirms the current state; the configuration matches the state shown when Enter is pressed; no new flag or environment variable is introduced.
- REQ-005.016: the offered document types are the document-type Seed entries and an unselected entry is not written at all.
- NFR-002.002: key input is a fixed command set and no typed record-type token is accepted.
- TECH-023: the full-screen selector detection, screen lifecycle, layout, keys, help overlay, resize, test seams, degraded path, and interrupt behaviour.

## Technical specification

- TECH-023 detection: the selector runs only when stdin and stdout are terminals; it degrades on `TERM=dumb`, a failed `stty`, or a terminal below the minimum size; the line-based fallback runs otherwise.
- TECH-023 screen lifecycle: alternate screen with `\x1b[?1049h`, cursor hide with `\x1b[?25l`, guard restoration of cursor, alternate screen, and `stty`, and the one-line recovery message when restoration fails.
- TECH-023 terminal mode: `stty -icanon -echo -isig -ixon min 1 time 0`, saved with `stty -g`, never `raw`, inherited stdin, no termios FFI.
- TECH-023 layout: title, rule, status line, table header `  Name                  Kind        Prefix    Folder`, group headings, `[x]` or `[ ]` rows, locked backlog rows, `>` cursor, clipping with ellipsis, footer, viewport, and full redraw.
- TECH-023 keys: `j` and down, `k` and up, space, `a`, `n`, Enter, `?`, Ctrl-D, Ctrl-C, `Ok(0)`, `ErrorKind::Interrupted`, ignored bytes, clamped navigation, and ignored control bytes.
- TECH-023 help overlay and resize: centred key panel closed by any key; size re-read before each redraw and after each key; degrade preserves selection.
- TECH-023 test seams: `KeySource`, `TerminalMode`, `SizeSource`, and the pure `render(state, size, color)` function; the state machine performs no other I/O.
- TECH-023 degraded path: list rendered once with the current selection and a line-based confirmation; no typed tokens; backlog entries never unselected.
- TECH-023 interrupt: Ctrl-C maps to an interrupted error with code 1 and message `interrupted` before validation, directory creation, or the configuration write; the guard restores first.
- TECH-029 seed expansion and write behaviour: selected document and decision entries expanded fully; backlog families always included; configuration validated before the write.
- TECH-008 init lifecycle: the walkthrough presents the Seed for selection and writes each selected entry fully expanded with the Seed prefix and directory.

## Test cases

- TC-201 (interactive half): completing the walkthrough with one decision type and a subset of document types writes only those entries, each fully expanded, and always writes the backlog families.
- TC-196: Ctrl-C in the full-screen selector restores the cursor, alternate screen, and terminal mode, exits 1 with `interrupted`, and writes no configuration and creates no directory.

## Vertical slice

- Schema: selection state for the Seed document and decision rows plus the locked backlog rows; no configuration schema change beyond the selection.
- API: CLI init entry point chooses the interactive path and delegates to the selector and the existing configuration assembly and write path.
- UI: full-screen terminal selector with grouped rows, cursor, selection, footer, help overlay, viewport, resize, and degraded line-based fallback.
- Tests: pure render snapshot tests, scripted key-source state-machine tests, terminal-mode fake tests, size-source resize and too-small tests, degraded-path tests, and a binary test for selection-driven configuration output.
- Other affected surface: terminal guard restoration, `stty` invocation, and the writer integration.

## Prefactoring

None beyond TASK-001, which provides the Seed expansion, configuration validation, and write path used after confirmation.

## Blocked by

- TASK-001 — Initialize a project unattended from the compiled Seed

## Verification evidence

- Build: `cargo build --workspace` from `apps/`.
- Automated tests: render snapshots, scripted key sequences, selection-then-write integration, degraded path, and interrupt handling.
- Integration or end-to-end tests: run the built binary under a pseudo-terminal for the interactive path and with redirected streams for the degraded path.
- Lint and static checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` from `apps/`.
- Manual verification, when required: run init in a scratch directory under `./.tmp/`, toggle rows, use help, resize, and confirm the written configuration matches the selection.

## Acceptance Criteria
- [ ] When stdin and stdout are terminals, init shows a full-screen selector grouped under Backlog, Decisions, and Documents with rows for task, milestone, release, every Seed decision type, and every Seed document type.
- [ ] The three backlog rows are shown selected and marked locked, the cursor never enters them and they cannot be toggled; space toggles a decision or document row, a selects all, n clears all, and j, k, and the arrow keys move with clamping.
- [ ] The frame shows the title with the project name, a full-width rule, status line, table header, footer, cursor marker, and selection markers; long text is clipped with an ellipsis, the frame redraws on each key, and ? opens and closes the help overlay.
- [ ] Enter, Ctrl-D, or end of input confirms the current selection; a non-terminal, TERM=dumb, failed stty, or terminal smaller than 18 rows by 60 columns degrades to the line-based path, which never accepts typed record-type tokens.
- [ ] Ctrl-C in the selector restores the cursor, alternate screen, and terminal mode, exits 1 with the message interrupted, and writes no configuration and creates no directory.
- [ ] On confirmation, only selected decision and document types are written fully expanded with Seed defaults, all three backlog families are written, and unselected types are absent.
- [ ] The written configuration matches the selection at confirmation and validates successfully.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
