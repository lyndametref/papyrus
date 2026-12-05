---
name: requirement-engineering
description: Analyse wishes into a Papyrus glossary, a normal context map, and atomic business, functional, and non-functional requirements.
---

# Requirement Engineering

## Papyrus

Use the `papyrus` CLI for every glossary, REQ, and NFR change. Never edit those managed files directly. `docs/requirements/context-map.md` is the only normal file; edit it directly.

Families: `glossary` (`GLO-001`), `req` (`REQ-001`, `REQ-001.001`), `nfr` (`NFR-001`, `NFR-001.001`). REQ and NFR groups are documents created before their children. Glossary terms have no groups; use `domain` and `context:<slug>` labels.

Glossary commands:

```sh
papyrus glossary list --json
papyrus glossary create "Superfat" --definition - --label domain --label context:batch-calculation --json <<'EOF'
The share of oils intentionally left unsaponified in a **Batch**.
_Avoid_: excess oil, lye discount
EOF
papyrus glossary edit GLO-001 --definition - --json <<'EOF'
The share of oils intentionally left unsaponified in a **Batch**.
EOF
papyrus glossary view GLO-001 --json
papyrus glossary status GLO-001 draft --json
papyrus glossary archive GLO-001 --json
```

Requirement commands (use `papyrus nfr` with the same commands for non-functional requirements):

```sh
papyrus req create-group "Batch Calculation" --description - --json <<'EOF'
Scope: lye, water, superfat, scaling, and precision.
Excludes: recipe storage and costing.
EOF
papyrus req create "Compute sodium hydroxide mass" --group REQ-001 --label functional --label context:batch-calculation --description - --reference "source:<path>" --json <<'EOF'
The system shall compute sodium hydroxide mass from oil mass, SAP value, superfat, and lye purity.

Acceptance criteria:
- Given valid inputs, when the user calculates, then the mass is shown in grams.
- Given invalid inputs, when the user calculates, then a validation error is shown and no result is produced.
EOF
papyrus req list --json
papyrus req view REQ-001.001 --json
papyrus req status REQ-001.001 draft --json
papyrus req archive REQ-001.001 --json
```

- `--group` takes a group ID, not a title, and is not available on `edit`; choose the group before creation.
- `--definition` and `--description` replace the whole body; `--label` and `--reference` append.
- `status` accepts `active`, `draft`, and `verified`. Use `archive` instead of `delete`; `delete --force` only with explicit approval.
- Run `papyrus check` before reporting completion. Do not run `check --fix` without explicit approval.
- Do not use `--editor`; it is interactive.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing record, a group ID error, or a change Papyrus cannot express.

## Input

Input may be long: read it fully, extract decisions, terms, and ambiguities, and never repeat it back.

## Frontier grilling

- Model the work as a design tree; ask only decisions whose prerequisites are settled.
- A question that depends on another open question waits for a later round.
- One round is at most five numbered questions.
- Give each question a recommended answer; a "yes" accepts it.
- Look up facts yourself; ask the user only for decisions.
- Wait for answers, then recompute the frontier.
- Do not write while a blocking answer is missing.
- Stop when the frontier is empty and the user confirms.

## Mode: domain

Triggered by `/analyse-domain`.

1. Read `papyrus glossary list --json` and `docs/requirements/context-map.md` if present.
2. Read the input and extract candidate terms, contexts, boundaries, relationships, aliases, and conflicts.
3. Grill only term meanings and context boundaries.
4. For each resolved term, create or edit one Papyrus glossary document.
5. Write or update `docs/requirements/context-map.md`.
6. Do not create REQ or NFR documents.

Glossary definition format:

```text
One or two sentences defining what the term is.
Bold related terms as **Term**.
_Avoid_: alias, synonym
```

Glossary labels: `domain`, `context:<slug>`.
Glossary references: source input or related record.

Context map format:

```text
# Requirement Contexts

## Contexts

### <Context name>
Purpose: <why this context exists>
Scope: <what belongs here>
Terms: **Term** (GLO-001), **Term** (GLO-002)
Boundaries: <what is excluded or handled elsewhere>
Groups: REQ-001 / NFR-001

## Relationships
- <Context A> -> <Context B>: <relationship>
```

Omit `Groups` until `/analyse` creates them.

## Mode: term

Triggered by `/add-term`.

1. Search the glossary for the term and its aliases.
2. Ask until the definition is unambiguous: what it is, what it is not, boundaries, related terms, context, and examples.
3. Create or edit the Papyrus glossary document.
4. Keep the definition to one or two sentences and list `_Avoid_` synonyms.
5. Update the term list in the matching context map entry.
6. Do not create REQ or NFR documents.

## Mode: requirements

Triggered by `/analyse`.

1. Read the glossary and context map before analysing the input.
2. If no context map exists, run domain analysis first or report the gap.
3. Classify each candidate with the table below.
4. Split compound statements into atomic requirements.
5. Assign each requirement to a context and a group.
6. Grill until the unequivocality checklist passes.
7. Check the whole requirement corpus for contradiction, grill until the corpus is coherent.
8. Create or reuse a REQ group and, when needed, an NFR group per quality attribute or other technical properties; group names match context names.
9. Create requirements with type and context labels plus source references.
10. Verify with `list`, `view`, and `papyrus check`.
11. Update the context map only if contexts or terms changed.


## Classification

| Statement | Write |
| --- | --- |
| Business outcome, value, or stakeholder need | REQ, label `business` |
| Observable system behavior | REQ, label `functional` |
| Measurable quality or limit | NFR, label `quality` |
| Mandatory, verifiable restriction on the solution | NFR, label `constraint` |
| Preference, library, pattern, or architecture choice | Design decision, outside the corpus |
| Unclear, compound, or contradictory | Not yet a requirement; ask |

A constraint is not a function.
If a constraint implies behavior, write the constraint and the behavior separately.

## Atomicity

- One subject, one trigger, one observable obligation, one test.
- Split `and`, `or`, `as well as`, and `including` when they join independent obligations.
- Split unrelated outcomes or thresholds.
- State units, ranges, defaults, precision, and failure behavior where material.
- Remove vague words such as `fast`, `secure`, `robust`, `appropriate`, and `etc.` unless defined measurably.
- Keep implementation detail out of functional requirements.

## Grouping

- Contexts are the primary grouping for business and functional requirements.
- NFR groups follow quality attributes or constraint themes and may repeat context names.
- Prefer 3–9 requirements per group; avoid one-requirement groups and `Misc`.
- Use labels and references for cross-cutting concerns instead of duplicate groups.
- Papyrus group membership is fixed at creation; choose the group before creating the requirement.

## Unequivocality checklist

- Scope, actors, triggers, and permissions are explicit.
- Inputs, outputs, units, ranges, defaults, precision, and validation are defined.
- Empty, invalid, boundary, and failure behavior is defined where material.
- Every NFR has a threshold, measurement conditions, and verification method.
- Every constraint has a source, rationale, and mandatory status.
- Conflicts and priorities are resolved or parked.
- Terminology is resolved through the glossary.
- A third party can test each requirement without asking the author what it meant.

## Completion

- Glossary terms are linked from their contexts.
- The context map is current.
- Every requirement has a group, type label, context label, and source reference.
- `papyrus check` reports no new issues.
- The final report lists IDs, assumptions, excluded design decisions, and open issues.
