---
name: plan-scope
description: Plan one scoped milestone into complete product-level tracer-bullet atomic tasks in Papyrus, with full context, coverage checks, blocking edges, and acceptance criteria.
---

# Planning

Turn **one planning scope** into:

- exactly **one milestone**;
- a dependency-ordered set of **atomic, product-level tracer-bullet tasks**;
- a documented coverage matrix proving the milestone scope is fully covered by requirements, technical specifications, test cases, and tasks.

## Papyrus

Use the `papyrus` CLI for every read and write. Never edit Papyrus-managed files directly. Run all commands from the repository root and add `--json` when parsing IDs, metadata, references, dependencies, or record lists.

Read records:

```bash
papyrus req list --json
papyrus nfr list --json
papyrus tech-spec list --json
papyrus test-case list --json
papyrus task list --json
papyrus milestone list --json
papyrus release list --json
papyrus decision list --json
papyrus rule list --json
papyrus glossary list --json
papyrus ui-spec list --json
papyrus ui-mockup list --json
papyrus search "<scope text>" --json
papyrus req view <REQ-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus tech-spec view <TECH-ID> --json
papyrus test-case view <TC-ID> --json
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus release view <REL-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
papyrus glossary view <TERM-ID> --json
papyrus ui-spec view <UI-ID> --json
papyrus ui-mockup view <MOCK-ID> --json
papyrus task list --milestone <MS-ID> --json
```

Create exactly one milestone. Milestones have no `--ac` option, so put acceptance criteria in the description:

```bash
papyrus milestone create "<scope title>" \
  --description - \
  --reference <REQ-ID> \
  --reference <NFR-ID> \
  --reference <TECH-ID> \
  --reference <TC-ID> \
  --json <<'EOF'
<populate from references/MILESTONE-TEMPLATE.md>
EOF
```

Assign an existing release only when the scope names it with `--release <REL-ID>`.

Create tasks in blocker-first order:

```bash
papyrus task create "<task title>" \
  --milestone <MS-ID> \
  --ordinal <n> \
  --depends-on <blocking TASK-ID> \
  --reference <REQ-ID> \
  --reference <NFR-ID> \
  --reference <TECH-ID> \
  --reference <TC-ID> \
  --ac "<testable acceptance criterion>" \
  --label atomic-ticket \
  --label tracer-bullet \
  --description - \
  --json <<'EOF'
<populate from references/TASK-TEMPLATE.md>
EOF
```

Correct planning output only when needed:

```bash
papyrus milestone edit <MS-ID> --description - --reference <REQ-ID> --json <<'EOF'
<full milestone body>
EOF
papyrus task edit <TASK-ID> --description - --depends-on <TASK-ID> --reference <REQ-ID> --ac "<criterion>" --json <<'EOF'
<full task body>
EOF
```

- `--ac`, `--reference`, and `--depends-on` add values; they do not replace existing ones. Read the record back and do not repeat an existing value.
- Repeat `--reference`, `--ac`, `--depends-on`, and `--label` for each value.
- Put milestone acceptance criteria in the description; put task acceptance criteria in `--ac` and references in `--reference`.
- The task `## Blocked by` section must match `--depends-on` exactly.
- Do not create or edit requirements, NFRs, specifications, test cases, decisions, rules, glossary entries, UI records, or releases.
- Do not set `--assignee` unless the scope explicitly names an owner.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing record, a create with no ID, a missing milestone assignment, or a dependency that references a missing task.

## Inputs

- The planning scope passed to `/plan`.
- The current conversation and repository context.
- Verified requirements, NFRs, technical specifications, test cases, decisions, business rules, UI artifacts, milestones, and tasks in Papyrus.
- Existing release assignment, only when the scope explicitly names a release.

## Hard rules

- **One planning session creates one milestone.** Do not create one milestone per requirement, feature, agent, or layer.
- **A task is a product-level deliverable, not an agent job.** Never create refinement, development, verification, backend, frontend, integration, or other role/layer tasks.
- **Each task is one vertical slice.** It cuts a narrow but complete path through every affected layer: schema, API, UI, tests, and any other affected surface. State `N/A` for layers that are genuinely unaffected; do not split the task by layer.
- **Each task is demoable or verifiable on its own.** If it cannot be demonstrated or verified independently, reshape or merge it.
- **Each task fits one fresh context window.** If it does not, split by behavior or deliverable, never by layer or agent.
- **Prefactoring comes first.** Add prefactoring tasks before the tasks that depend on them.
- **Every task declares `Blocked by`.** The section names the tasks that must be completely implemented before this task starts. Use `None (can start immediately)` when there are no blockers.
- **`Blocked by` is reflected in Papyrus dependencies.** The prose section and task dependencies must agree.
- **Every task carries its full execution context.** Include the applicable requirement text, specification behavior, test-case references, scope boundaries, affected layers, and verification expectations. Prefer module/interface names over file paths; include file paths only when they are essential.
- **Every task has acceptance criteria.** Derive them from the requirements, technical specifications, and test cases. Each criterion must be testable and traceable to a source.
- **Do not invent scope, requirements, specifications, test cases, IDs, dependencies, priority, or acceptance criteria.** If required documentation is missing, stop and report the gap.
- **Managed records are read and written only through the `papyrus` CLI.**

## Procedure

### 1. Ingest and interpret the planning scope

Use the `/plan` argument first, then the current conversation and repository context.

1. If the argument names records, resolve each ID.
2. If the argument is free text, search the project records for matching requirements, specifications, test cases, and tasks.
3. Restate the scope in one paragraph.
4. List what is in scope and what is explicitly out of scope.
5. If the scope is empty, contradictory, or cannot be resolved without guessing, ask one focused question and stop.

Do not start reading or writing Papyrus records until the scope statement is clear.

### 2. Resolve the full documentation scope

Find every document needed to plan the scope, including transitive dependencies.

Use the discovery commands above to find:

- requirements and NFRs;
- technical specifications;
- test cases;
- existing tasks and milestones;
- decisions and ADRs;
- business rules;
- glossary terms;
- UI specifications and mockups;
- releases, when the scope names one.

Follow each record's references until the documentation set is closed.

Record the resolved set as the **documentation scope** for this planning session. Do not add unrelated records.

### 3. Read the full context

Read the complete body of every document in the documentation scope, not only its title or metadata. Use the read commands above.

Pay particular attention to:

- requirement acceptance criteria;
- NFR targets and verification methods;
- technical specification behavior, flows, states, contracts, validation, and error handling;
- test-case preconditions, steps, and expected results;
- existing task dependencies and milestone assignments;
- decisions that constrain the implementation.

### 4. Run the coverage gate before writing

Build a coverage matrix:

| Requirement | NFR | Technical specification | Test cases | Dependencies | Proposed task |
| --- | --- | --- | --- | --- | --- |
|  |  |  |  |  |  |

The gate passes only when:

- every requirement and NFR in scope has a matching technical specification section;
- every requirement and NFR in scope has at least one test case;
- every test case traces back to a requirement, NFR, or business rule;
- the technical specification and test cases are consistent with the requirements;
- no scope item is covered only by an unrelated or generic document;
- all referenced dependencies exist and are readable.

If any item is missing or contradictory:

1. Stop before creating the milestone or tasks.
2. Report the exact missing or conflicting IDs.
3. State what must be authored or corrected first.
4. Do not create placeholder tasks.

A non-code scope may legitimately have no technical specification or test case. In that case, the user must explicitly confirm the exception, and the reason must be recorded in the milestone description.

### 5. Create exactly one milestone

Use the milestone create command above.

Rules:

- Use the scope title, not an agent or task-kind title.
- Include the planning scope, in-scope and out-of-scope statements, coverage matrix, milestone acceptance criteria, constraints, and exceptions.
- Add every scope record as a reference.
- Capture the returned milestone ID.
- Read the milestone back and confirm it matches the intended scope.

If a milestone already exists for this planning session, do not create a second one. Stop and ask whether to update the existing milestone or start a new session.

### 6. Slice the scope into atomic tasks

Apply the vertical slicing rules:

1. Each task cuts a narrow but complete path through every affected layer.
2. Each completed task is demoable or verifiable on its own.
3. Each task is sized to fit one fresh context window.
4. Prefactoring tasks come first.
5. Blocking edges are real: a task is blocked only by work that must be completely implemented before it can start.

Do not create tasks such as:

- "refine requirements";
- "implement backend";
- "implement frontend";
- "write tests";
- "verify milestone";
- "task for backend-dev";
- any task whose only purpose is to give an agent something to do.

When a wide refactor cannot land as one vertical slice, sequence it as expand-contract:

1. expand: add the new form beside the old;
2. migrate: move call sites in batches sized by blast radius;
3. contract: delete the old form once no caller remains.

Every expand, migrate, and contract task must still be independently verifiable.

### 7. Create tasks in blocker-first order

Use the task create command above.

Order tasks so every blocker is created before its dependents.

For each task:

- assign the owning milestone;
- set the ordinal;
- add every blocking task as a dependency;
- add every applicable requirement, NFR, specification, test case, decision, rule, and UI record as a reference;
- add every acceptance criterion;
- add the `atomic-ticket` and `tracer-bullet` labels;
- write the full description from `references/TASK-TEMPLATE.md`;
- create the task and capture its ID;
- read the task back and confirm it matches the intended record.

The task description must contain a `## Blocked by` section that lists each blocking task as `<TASK-ID> — <title>`, or `None (can start immediately)`.

Create blockers first so real task IDs can be written into `Blocked by`.

### 8. Validate the plan

The plan is valid only when:

- exactly one milestone was created for the planning session;
- the milestone describes the full scope and coverage matrix;
- every in-scope requirement and NFR maps to at least one task;
- every task is a vertical, product-level deliverable;
- no task exists only for an agent, layer, refinement step, or verification step;
- every task is independently demoable or verifiable;
- every task is sized for one fresh context window;
- prefactoring is ordered before dependent work;
- every task has a `## Blocked by` section;
- every dependency exists, is created earlier, and is reflected in Papyrus task dependencies;
- the dependency graph is acyclic;
- every task has acceptance criteria derived from requirements, specifications, and test cases;
- every task references its requirements and links its test cases;
- the milestone coverage matrix uses the same requirement, specification, and test-case records attached to the milestone;
- no task contains invented scope or untraceable acceptance criteria.

Use `papyrus milestone view`, `papyrus task list --milestone`, and `papyrus task view` to confirm the milestone contents and each task record.

Fix defects only through Papyrus commands, then re-run the validation.

### 9. Report

Report:

- **Planning scope**: statement and source argument/context.
- **Documentation scope**: IDs read.
- **Coverage**: requirement/NFR -> specification -> test cases -> task.
- **Milestone**: ID and title.
- **Tasks in order**: ID, title, ordinal, blocked by.
- **Validation**: pass or defects.
- **Exceptions**: explicitly confirmed non-code/no-test cases, or `none`.
- **Open questions**: or `none`.

Do not include implementation, refinement, verification, or audit results.

## Task content rules

`references/TASK-TEMPLATE.md` is the authoritative structure for every task description. Fill every field. Use `N/A` with a reason only where a section genuinely does not apply.

Papyrus metadata stays in Papyrus command fields, not in the description:

- acceptance criteria: `--ac`;
- references: `--reference`;
- dependencies: `--depends-on`;
- milestone, ordinal, labels, assignee, release, and type: their corresponding options.

The only metadata mirrored in the description is `## Blocked by`, which must match `--depends-on` exactly.

## Acceptance criteria rules

- One acceptance criterion per criterion field.
- Each criterion is specific, testable, and independently verifiable.
- Each criterion traces to a requirement, NFR, specification behavior, or test case.
- Include normal behavior, error behavior, and relevant edge cases when the sources require them.
- Do not write implementation steps as acceptance criteria.
- Do not add a criterion that no requirement, specification, or test case supports.
- If a requirement and a test case conflict, stop and report the conflict instead of choosing one.

## Stop conditions

Stop and report when:

- the planning scope is missing or ambiguous;
- a referenced requirement, NFR, technical specification, or test case cannot be found;
- a scope item has no technical specification coverage;
- a scope item has no test case and the user has not explicitly confirmed a non-code/no-test exception;
- requirements, specifications, and test cases contradict each other;
- the dependency graph is cyclic or a blocker does not exist;
- a milestone already exists for this planning session;
- Papyrus fails or returns an unexpected result;
- the plan would require creating or editing requirements, specifications, test cases, decisions, or source code.

## References

- `references/MILESTONE-TEMPLATE.md`
- `references/TASK-TEMPLATE.md`
