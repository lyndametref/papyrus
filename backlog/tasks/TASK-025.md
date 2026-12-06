---
id: TASK-025
title: "View a decision record in the console"
created_date: '2026-12-06T13:04:28Z'
updated_date: '2026-12-06T15:38:32Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-004.003
  - REQ-004.001
  - REQ-004.002
  - REQ-001.004
  - REQ-005.010
  - NFR-002.002
  - TECH-002
  - TECH-004
  - TECH-006
  - TECH-009
  - TECH-010
  - TECH-031
  - TECH-032
  - TECH-034
  - GLO-001
  - GLO-018
  - TC-271
  - TC-050
status: Done
assignee: []
milestone: MS-005
dependencies: []
ordinal: 1
documentation: []
type: null
---

## Description
# View a decision record in the console

## Goal

A project contributor can open any decision record of a configured decision type in the console and read its type, status, decision text, context, consequences, metadata, and successor.

## Product context

REQ-004.003 makes the single-record view the way a contributor reads the reasoning behind the project. After this task, `papyrus <slug> view <ID>` works for every configured decision type, including archived decisions and superseded decisions whose successor is named. It establishes the decision read model and command family that the list task reuses.

## Scope

- Build a command family for every configured decision type, named by its slug, with a `view` verb and no shared `decision` command, no `--decision-type` option, and no identifier shorthand.
- Resolve a decision identifier by deriving the type from the configured prefix and applying the folder layout: the decision root when one type is configured, the type's directory when two or more are, and the enclosing `archive/` subfolder for an archived decision.
- Parse the front matter (`id`, `title`, `status`, `labels`, `references`, `created_date`, `updated_date`, `superseded_by`) and the Nygard body sections `Decision`, `Context`, and `Consequences`.
- Render the identifier, title, type, status, decision text, context, consequences, creation date, update date, labels, and references; name the successor identifier when the decision is superseded.
- Resolve an archived decision and show its stored status.
- Emit plain text by default, values without console formatting under `--json`, and readable content under `--no-color`.
- Reject an unknown identifier, or an identifier whose prefix names no configured decision type, as record not found (exit 3).
- Reject an identifier containing an embedded newline with the validation outcome (exit 4) and write nothing.
- Keep the view read-only.

## Out of scope

- Listing decisions; that is a separate task.
- Creating, editing, deleting, proposing, accepting, rejecting, deprecating, superseding, and archiving decisions.
- Rejecting an edit of an archived decision, which needs the `edit` verb from REQ-004.001.
- Browser presentation.
- Adopting a record that lacks front matter and writing any front-matter key.
- Configuration changes and configuration validation.

## Requirements

- `papyrus <slug> view <ID>` shows the identifier, title, type, status, decision text, context, consequences, creation date, update date, labels, and references (REQ-004.003).
- A superseded decision's view names its successor (REQ-004.003, REQ-004.002).
- A decision moved to the archive folder remains viewable (REQ-004.003, REQ-004.002).
- The decision type is derived from the identifier prefix, and the slug selects the configured decision type (REQ-004.001).
- Plain text is the default, `--json` applies to every output-producing command, and the exit codes are 0 success, 2 usage, 3 record not found, and 4 validation or conflict (REQ-001.004).
- Front matter is authoritative for the keys it carries, and the decision status is stored in the front-matter `status` key (REQ-005.010, REQ-004.001).
- An identifier containing an embedded newline is rejected with a validation outcome and writes nothing (NFR-002.002).
- `--no-color` or `NO_COLOR` disables ANSI colour output (REQ-001.004).

## Technical specification

- TECH-032 shared rules: plain text is the default, `--json` carries values without console formatting, `--no-color` keeps content readable, references appear on every view, an archived record is viewable, and an unknown or unconfigured record is not viewable.
- TECH-032 Decision view defines the rendered fields and the successor naming.
- TECH-031 CLI and Browser Parity and General Keys require stored metadata to be shown verbatim, never derived from the body.
- TECH-010 Decision lists the title, decision text, context, consequences, labels, references, and the optional successor attribute.
- TECH-009 Command tree and Decision command families require one family per configured slug with the fixed `view` verb, no shared `decision` command, no `--decision-type` option, and no identifier shorthand for decisions.
- TECH-006 The `decision_types` Map and TECH-004 Record Layout define the prefix, the directory, one-type versus multi-type placement, and the `archive/` subfolder.
- TECH-002 Common Options and Outcomes defines `--json`, `--no-color`, and the exit-code table.
- TECH-034 Input Sanitization requires the identifier to be sanitized before lookup and a value with an embedded newline to be rejected with the validation outcome.

## Test cases

- TC-271: the view shows every listed field, the superseded decision names its successor, and the archived decision remains viewable with its stored status.
- TC-050: an identifier containing an embedded newline exits with the validation outcome (exit 4) and leaves the record unchanged.

No dedicated test case covers the command-family help assertion; TECH-009 specifies it.

## Vertical slice

- Schema: N/A; no stored key, identifier, or layout changes.
- API: the decision command family, identifier-to-record resolution by configured prefix, the decision read model, and the console view renderer.
- UI: the console decision view in plain text, JSON, and no-colour modes.
- Tests: integration tests for TC-271 and TC-050 plus unit tests for type derivation, successor rendering, and archived resolution.
- Other affected surface: root help listing and per-family help for each configured decision slug.

## Prefactoring

none

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace from apps/
- Automated tests: cargo test --workspace from apps/
- Integration or end-to-end tests: decision view integration tests covering TC-271 and TC-050
- Lint and static checks: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings
- Manual verification, when required: view proposed, superseded (with successor), and archived decisions of two configured types, under `--json` and `--no-color`

## Acceptance Criteria
- [ ] papyrus <slug> view <ID> prints the identifier, title, type, status, decision text, context, consequences, creation date, update date, labels, and references of a decision of a configured type.
- [ ] A superseded decision's view names its successor identifier.
- [ ] An archived decision remains viewable and shows its stored status.
- [ ] An identifier whose prefix names no configured decision type, or an unknown identifier, produces no view and exits 3.
- [ ] The view shows the decision type derived from the identifier prefix and never treats the invoked slug alone as the type.
- [ ] The JSON output carries the same values without console formatting, and no-colour mode disables styling while keeping the content readable.
- [ ] papyrus --help lists each configured decision type's command family and no shared decision command, and papyrus <slug> <ID> without a verb is a usage error.
- [ ] An identifier containing an embedded newline is rejected with the validation outcome (exit 4) and writes nothing.
- [ ] Viewing a decision writes no record, configuration, or other persistent file.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
