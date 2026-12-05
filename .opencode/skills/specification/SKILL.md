---
name: specification
description: Create, check, and correct technical specifications and test cases for a scoped set of requirements, with mandatory whole-corpus coherence.
---

# Specification

Turn a requirement scope into technical specifications that fully cover it, then keep those specifications coherent with the whole specification corpus and covered by integration test cases.

Every session runs three passes:

1. **Scope coverage** — every in-scope requirement is expressed as technical behavior.
2. **Whole-corpus coherence** — the changed specifications agree with every other specification and with the requirements, decisions, rules, and glossary. This pass is mandatory even when the scope is one requirement.
3. **Test coverage** — the scoped specifications and requirements are covered by Gherkin test cases; missing cases are created and incorrect cases are corrected.

## Papyrus

Use the `papyrus` CLI for every managed read and write. Never edit Papyrus-managed files directly. Run all commands from the repository root and add `--json` when parsing IDs, metadata, references, or record lists.

Read records:

```bash
papyrus req list --json
papyrus nfr list --json
papyrus tech-spec list --json
papyrus test-case list --json
papyrus decision list --json
papyrus rule list --json
papyrus glossary list --json
papyrus req view <REQ-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus tech-spec view <TECH-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
papyrus glossary view <TERM-ID> --json
papyrus search "<scope text>" --json
papyrus check --json
```

Create or correct a technical specification:

```bash
papyrus tech-spec create "<behavior surface title>" \
  --description - \
  --reference <REQ-ID> \
  --reference <NFR-ID> \
  --json <<'EOF'
<populate from references/TECH-TEMPLATE.md>
EOF
papyrus tech-spec status <TECH-ID> draft --json
papyrus tech-spec edit <TECH-ID> \
  --title "<behavior surface title>" \
  --description - \
  --reference <REQ-ID> \
  --json <<'EOF'
<complete replacement body>
EOF
papyrus tech-spec status <TECH-ID> verified --json
```

Create or correct a test case:

```bash
papyrus test-case create "<scenario title>" \
  --description - \
  --reference <REQ-ID> \
  --reference <TECH-ID> \
  --json <<'EOF'
<populate from references/TEST-CASE-TEMPLATE.md>
EOF
papyrus test-case status <TC-ID> draft --json
papyrus test-case edit <TC-ID> \
  --title "<scenario title>" \
  --description - \
  --reference <REQ-ID> \
  --reference <TECH-ID> \
  --json <<'EOF'
<complete replacement body>
EOF
papyrus test-case status <TC-ID> verified --json
```

- `--description` replaces the whole body; read the existing body first and preserve every statement that still applies.
- `--reference` appends; it does not replace. Read the record back and do not add a reference that already exists.
- Papyrus has no option to remove one reference. If an existing record has a wrong reference, stop and report it. Do not archive, delete, or recreate the record without explicit approval.
- Repeat `--reference` once per value.
- The create commands may leave a record at the configured default status `active`; set `draft` immediately when the record is still being written.
- Do not use `--editor`; it is interactive.
- Use `archive` instead of `delete`. Use `delete --force` only with explicit approval.
- Run `papyrus check` before reporting completion. Do not run `check --fix` without explicit approval.
- Use `./.tmp/` only for transient drafts and remove them before finishing.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing record, a reference that cannot be attached, or a change Papyrus cannot express.

## Inputs

- The scope passed to `/specify`: one requirement, a list of requirements, one requirement group, or a search phrase that resolves to requirements.
- The whole Papyrus corpus: requirements, NFRs, technical specifications, test cases, decisions, rules, and glossary terms.
- `docs/requirements/context-map.md`, a normal file read directly and never edited by this skill.
- The current conversation and repository context.

## Hard rules

- **Only technical specifications and test cases are written.** Never create or edit requirements, NFRs, business rules, decisions, glossary terms, UI records, tasks, milestones, releases, or source code.
- **Whole-corpus coherence is always checked.** A single-requirement scope does not narrow the coherence pass.
- **A requirement is covered only by behavior, not by a title or a reference.** At least one technical specification must state how the system satisfies every in-scope obligation, threshold, default, boundary, and failure outcome.
- **A technical specification states behavior, not requirements.** Do not copy requirement text, user stories, acceptance criteria, traceability lists, or task, milestone, or release IDs into the body. Traceability lives in `--reference` metadata.
- **Every material behavior is testable.** Every in-scope requirement and every material behavior in a changed specification has at least one test case.
- **One behavior has one owner.** Prefer extending the existing specification that owns the behavior surface over creating a new specification.
- **Do not invent scope or behavior.** If a requirement, decision, rule, or glossary term is missing, ambiguous, or contradictory, stop and report the gap.
- **Stay in scope.** Correct the scoped specifications and their references. Report defects in unrelated records instead of silently rewriting them.
- **Draft while working; verified only after validation.** A record is set to `verified` only when the complete validation pass succeeds.
- **Managed records are read and written only through the `papyrus` CLI.**

## Procedure

### 1. Resolve the scope

Use the `/specify` argument first, then the current conversation and repository context.

1. Split the argument into identifiers and free text.
2. Resolve a requirement group ID such as `REQ-001` or `NFR-001` to its member requirements. A group document is not itself a requirement; use the members whose `metadata.group` equals the group ID.
3. Resolve free text with `papyrus search "<text>" --json` and keep only `REQ-` and `NFR-` member records. Ignore non-requirement hits.
4. Reject a scope that names only tasks, milestones, releases, technical specifications, test cases, or decisions. Those are not requirement scopes.
5. Read the complete body of every in-scope requirement and NFR.
6. If the scope is empty, names an archived requirement, or cannot be resolved without guessing, ask one focused question and stop.
7. If an in-scope requirement is still `draft`, continue but keep every resulting technical specification and test case in `draft` status and report that the upstream requirement is not verified.

Restate the resolved scope in one paragraph before writing.

### 2. Read the corpus

Read the corpus before judging coverage.

- Read the metadata of every REQ, NFR, TECH, TC, decision, rule, and glossary record with the list commands.
- Read the full body of every technical specification, not only the ones that reference the scope.
- Read the full body of every in-scope requirement and NFR, and of every requirement or NFR referenced by a technical specification in scope.
- Read the full body of every test case that references the scope, references an affected technical specification, or verifies the same behavior surface. Use the list metadata to find them.
- Read every decision, rule, and glossary term that constrains the affected behavior.
- Read `docs/requirements/context-map.md` when it exists.

Record a baseline `papyrus check --json` result before the first write. Do not repair baseline findings unless they block the scope.

### 3. Build the scope coverage matrix

Extract every obligation from the in-scope requirements: each stated behavior, threshold, unit, range, default, precision, state transition, validation rule, boundary, and error outcome. Do not treat a requirement as covered by its title alone.

Fill one row per obligation:

| Requirement/NFR | Obligation | Owning TECH section | Existing test cases | Gap |
| --- | --- | --- | --- | --- |
|  |  |  |  |  |

The scope gate passes only when:

- every obligation maps to a technical specification statement that specifies it;
- every mapped statement is traceable to a source that its specification references;
- every obligation maps to at least one planned test case, created or corrected in this session;
- no two mapped statements contradict each other.

If an obligation cannot be specified or tested without a decision, stop and report it before writing.

### 4. Create or correct the technical specification

Prefer the existing specification that owns the behavior surface. Create a new specification only when no existing specification owns it.

For each affected specification:

1. Set the status to `draft` before changing it.
2. Write the complete body from `references/TECH-TEMPLATE.md`.
3. Cover the mapped obligations as normative behavior: inputs, outputs, units, ranges, defaults, precision, states, flows, contracts, validation, errors, boundaries, limits, and failure behavior where material.
4. State the boundary in `## Description`: what this specification owns and which adjacent surfaces belong elsewhere.
5. Do not restate behavior owned by another specification. Name the owning specification in the boundary instead.
6. Attach every covered requirement and NFR as a reference. Also attach a decision, rule, or glossary term when it constrains the behavior.
7. Never attach a task, milestone, release, technical specification, or test case as a technical-specification reference.
8. Read the record back and confirm the body and references match the intended coverage.

When a requirement spans several behavior surfaces, use several specifications, each referencing the same requirement. When several requirements share one behavior surface, keep one specification that references all of them.

### 5. Run the whole-corpus coherence pass

This pass is mandatory and covers every technical specification, not only the scoped ones.

Check:

1. **Reference integrity** — every reference on a technical specification resolves; every in-scope requirement is referenced by at least one technical specification; no reference points to a planning record.
2. **Single ownership** — each behavior surface has one owning specification. Duplicate statements are removed from the non-owner, or the boundary is made explicit in both descriptions.
3. **Contradiction** — no two specifications require incompatible behavior, values, formats, defaults, units, statuses, exit codes, paths, or lifecycle transitions.
4. **Shared definitions** — identifiers, prefixes, statuses, verbs, exit codes, folder paths, file formats, field names, defaults, and limits mean the same thing everywhere they appear.
5. **Requirement fit** — every in-scope obligation is present and every technical-specification statement traces to a source on its record.
6. **Decision, rule, and glossary fit** — no specification contradicts an accepted decision, a business rule, or a glossary definition.
7. **Staleness** — corrected behavior does not leave an outdated statement, boundary, or reference in the same specification or in a dependent specification.
8. **Whole corpus** — compare the scoped specifications against every other technical specification, not only against their direct references.

Correct the scoped specifications and their references directly. Correct another specification only when the scoped change made it wrong, or when it contradicts a verified requirement or accepted decision and the correction is unambiguous. Report every such correction.

Stop and report when a coherence defect:

- requires a new or changed decision;
- rewrites unrelated behavior;
- conflicts with another verified requirement;
- would expand the requested scope.

Do not expand the scope to close an unrelated coverage gap. Record the gap in the report instead.

### 6. Run the test-case coverage pass

Use the finalized technical specifications as the source of expected behavior.

Coverage granularity:

- every in-scope requirement and NFR has at least one test case;
- every material behavior in each changed specification has at least one test case, including its normal outcome and any material error, boundary, state, limit, or default outcome;
- one test case may cover several requirements when one scenario genuinely verifies all of them.

For each gap:

1. Reuse an existing test case when it already verifies the behavior, even if its references need correction.
2. Rewrite a vague, non-Gherkin, or contradictory test case with `papyrus test-case edit`.
3. Create a new test case only when no existing case verifies the behavior.
4. Keep one scenario and one `WHEN` block per test case. Split a behavior that needs several triggers or several independent outcomes.
5. Write the body from `references/TEST-CASE-TEMPLATE.md`. Every step is observable behavior; never name internal functions, endpoints, tables, selectors, or other implementation detail.
6. Reference every covered requirement and NFR and every owning technical specification.
7. Set the status to `draft` before changing an existing test case.
8. Read the record back and compare its expected results with the technical specification.

If a material behavior cannot be expressed as one testable scenario, stop and report a specification or testability gap instead of merging scenarios.

Do not write test implementation code. Do not edit source tests.

### 7. Validate

Re-read every created or corrected record with `papyrus tech-spec view` and `papyrus test-case view`.

The session passes only when:

- every in-scope obligation is covered by a technical-specification statement;
- every in-scope requirement and NFR is referenced by at least one technical specification;
- every changed technical specification references every requirement and NFR it covers;
- every changed test case references every requirement and NFR it covers and every owning technical specification;
- every material behavior in each changed specification has at least one test case;
- all expected results agree with the specifications;
- no duplicate specification, duplicate test case, or contradictory statement remains;
- the whole-corpus coherence pass found no unresolved contradiction in scope;
- `papyrus check` reports no new finding compared with the baseline.

If a check fails, correct the affected record and rerun the validation. Do not set a failing record to `verified`.

After validation succeeds, set each completed technical specification and test case to `verified`, except when an in-scope requirement is still `draft`; keep those records `draft` and report why.

### 8. Report

Report:

- **Scope**: resolved requirement and NFR IDs, group expansion, and source argument.
- **Corpus read**: counts and IDs of technical specifications and test cases read.
- **Coverage matrix**: requirement/NFR -> specification -> test cases.
- **Technical specifications**: created, edited, or unchanged, with IDs, titles, references, and status.
- **Test cases**: created, edited, or unchanged, with IDs, titles, references, and status.
- **Whole-corpus coherence**: pass or findings, with every correction made outside the scope.
- **Validation**: `papyrus check` result and any remaining draft records.
- **Open gaps**: missing decisions, ambiguous requirements, testability gaps, or `none`.

## Stop conditions

Stop and report when:

- the scope is missing, empty, archived, or cannot be resolved to requirements;
- an in-scope requirement is contradictory or too ambiguous to specify;
- a required decision, rule, or glossary definition does not exist;
- an obligation cannot be specified without inventing behavior;
- a material behavior cannot be expressed as one testable scenario;
- the whole-corpus pass reveals a contradiction that needs a decision or an out-of-scope rewrite;
- Papyrus fails or returns an unexpected result;
- the work would require editing requirements, NFRs, rules, decisions, glossary terms, UI records, tasks, milestones, releases, or source code.

## References

- `references/TECH-TEMPLATE.md`
- `references/TEST-CASE-TEMPLATE.md`
