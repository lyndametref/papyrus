---
id: TASK-032
title: "Remove redundant Seed validation and browser identifier tests"
created_date: '2026-12-06T17:06:23Z'
updated_date: '2026-12-06T19:45:14Z'
labels:
  - atomic-ticket
  - tracer-bullet
references:
  - REQ-005.016
  - REQ-001.004
  - REQ-004.001
  - NFR-002.002
  - TECH-008
  - TECH-034
  - TECH-023
  - TC-049
  - TC-050
  - TC-051
  - TC-199
  - TC-201
status: Done
assignee: []
milestone: MS-006
dependencies: []
ordinal: 6
documentation: []
type: null
---

## Description
# Remove redundant Seed validation and browser identifier tests

## Goal

Drop two redundant test cases while keeping the compiled-Seed contract and the identifier-validation branch fully covered.

## Product context

The validation-only compiled-Seed test repeats the parse and validation already performed by the seed-embedding test, which also checks configured type counts, and the build script validates the Seed. The formatted and Markdown embedded-newline browser tests both exercise identifier validation in the same record handler before a record is resolved or typed, and assert the same 400 response and message.

## Scope

- Remove should_accept_the_compiled_seed, keeping the test that embeds a parseable and valid Seed and checks the configured type counts.
- Keep one of the formatted or Markdown embedded-newline browser tests that covers the shared identifier-validation branch.
- Keep the build-time Seed validation check and the sanitization contract tests intact.
- Do not change any production validation or error behavior.

## Out of scope

- Changing the Seed file, build script, validation code, or browser handler.
- Removing the remaining Seed test or the remaining identifier-validation test.
- Editing specification, requirement, or test-case records.

## Requirements

- REQ-005.016: the Seed is one configuration file compiled into the core library at build time and read only by init.
- REQ-004.001: the decision-type Seed is covered by its own requirement and init behavior.
- REQ-001.004: common CLI controls and validation outcomes.
- NFR-002.002: every user-supplied value is sanitized before use and invalid values are rejected without a write.

## Technical specification

- TECH-008 File and embedding: include_str! exposes SEED_CONFIG, and the build validates the Seed as a configuration document so an invalid Seed fails the build.
- TECH-034 Scope and Contract: sanitization runs before structural validation, lookup, path resolution or write; control characters are rejected in identifier-like values.
- TECH-023 Detection: TERM=dumb selects the line-based fallback; the browser identifier tests use the shared record handler, not the terminal path.

## Test cases

- TC-199: init creates the stores and configuration and refuses an existing configuration without --force.
- TC-201: the walkthrough writes selected Seed entries and a non-interactive run writes every entry.
- TC-050: identifiers containing embedded newlines are rejected.
- TC-049: titles containing embedded newlines are rejected.
- TC-051: single-line metadata values containing embedded newlines are rejected.

## Vertical slice

- Schema: N/A — no stored format changes.
- API: N/A — no production interface changes.
- UI: N/A — no rendered markup changes.
- Tests: removal of one validation-only Seed test and one duplicate browser identifier test; retained tests unchanged.
- Other affected surface: none.

## Prefactoring

none.

## Blocked by

- None (can start immediately)

## Verification evidence

- Build: cargo build --workspace --locked from apps/, confirming build-time Seed validation still runs.
- Automated tests: cargo test --workspace --locked --no-fail-fast from apps/.
- Integration or end-to-end tests: remaining compiled-Seed test and the surviving browser embedded-newline test.
- Lint and static checks: cargo fmt --check and cargo clippy --workspace --locked -- -D warnings.
- Manual verification, when required: confirm the removed assertions are still covered by the retained tests and the build script.

## Acceptance Criteria
- [ ] The compiled Seed still parses and validates at build time, and init still writes selected entries fully expanded while a non-interactive run writes every entry of both families (TC-199, TC-201).
- [ ] One record-handler test still proves that an identifier containing an embedded newline is rejected with a validation outcome, exit code 4, and no record change (TC-050).
- [ ] Titles and single-line metadata containing embedded newlines remain rejected with exit code 4 and no write (TC-049, TC-051).
- [ ] The validation-only compiled-Seed case and one of the two duplicate browser identifier-validation cases are removed with no other behavioral case dropped.
- [ ] The TECH-008 and TECH-034 sections describing Seed embedding and build validation and the sanitization contract still match the implemented code after the test removal; compare each affected section with the code and report any drift for a separate specification correction, without editing specification records in this task.
## Comments
- **quality-gatekeeper**: Reviewed by quality-gatekeeper: pass
