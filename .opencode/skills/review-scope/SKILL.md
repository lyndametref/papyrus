---
name: review-scope
description: "Read-only acceptance-criteria and scope-creep review for one implemented task: every AC proven, and nothing outside the task delivered."
---

# Review Scope

Procedure for the `quality-gatekeeper` agent. This skill checks that the task is complete and that no scope creep occurred. It never fixes or changes anything.

Read Papyrus records with the `papyrus` CLI; never edit them. Use `papyrus task view <TASK-ID> --json` and `papyrus milestone view <MS-ID> --json`, plus the appropriate `view` command for each referenced record. If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

## Inputs

- The task ID.
- The task description, metadata, and acceptance criteria.
- The owning milestone and the task references.
- The implementation and tests under `apps/`.

## Procedure

### 1. Read the task contract

Use `papyrus task view` and `papyrus milestone view` to read the task and its owning milestone.

Read the full task content. Extract:

- every acceptance criterion from the task content and from metadata, when present;
- the stated goal, scope, out-of-scope section, and vertical slice;
- the `## Blocked by` section and `metadata.dependencies`;
- every `REQ`, `NFR`, `TECH`, `TC`, decision, and rule reference.

Read the referenced records needed to judge the behavior with the corresponding Papyrus `view` command.

If an acceptance criterion, reference, or expected behavior is unreadable or ambiguous, return `blocked`.

### 2. Build the acceptance matrix

Create one row per acceptance criterion:

| Acceptance criterion | Implementation | Verification | Result |
| --- | --- | --- | --- |
|  | file/function | test/command | pass/fail/blocked |

Rules:

- A criterion is `pass` only with concrete evidence in the code and a test or command that proves it.
- A criterion without evidence is `fail`; do not assume it from the task title or the implementer's report.
- Run the relevant tests yourself. Do not accept a reported result on trust.
- Check the normal path, the error path, and every edge case named by the criterion or its test cases.

### 3. Check test coverage of the behavior

1. Every referenced test case that applies to this task has an implemented test, or a documented reason it is covered at another level.
2. Bug fixes have a regression test that fails without the fix.
3. No existing test was weakened, skipped, or deleted to make the change pass.
4. Tests are deterministic and exercise the behavior through the public surface where practical.

### 4. Check for missing scope

The task fails when:

- any acceptance criterion is not implemented;
- a required error or edge path is missing;
- a referenced test case is unimplemented without a documented reason;
- a behavior described in the task's scope is only partially delivered.

Do not accept a partial task to keep the review green.

### 5. Check for scope creep

Use the repository diff and the task contract:

```bash
git status --short
git diff --name-only
git diff
```

Flag as scope creep:

- a change outside `apps/`, except the current task's expected status metadata under `backlog/tasks/<TASK-ID>.md`;
- a change to requirements, specifications, test cases, decisions, task scope, task acceptance criteria, task dependencies, or `.opencode/`;
- a new dependency, public API, command, flag, configuration key, or module not required by an acceptance criterion or referenced specification;
- an unrelated refactor, rename, formatting sweep, or file move;
- behavior that belongs to a later task or an out-of-scope item;
- speculative abstraction or structure with no acceptance-criterion justification;
- a weakened or deleted test.

Changes from earlier tasks already marked `Done` in the same milestone are not scope creep for this task. If the change set cannot be attributed, return `blocked`.

### 6. Decide the scope verdict

Return `pass` only when:

- every acceptance criterion passes with evidence;
- every applicable test case is implemented and passing;
- no scope creep is found;
- no required behavior is missing.

Return `corrections required` for any failure. Return `blocked` when the task contract, a reference, or the change set cannot be verified.

## Report

Return:

- **Task**: ID and title.
- **Acceptance matrix**: criterion -> implementation -> verification -> result.
- **Test cases**: linked test cases -> implemented/passing or missing.
- **Scope creep**: findings with file and evidence, or `none`.
- **Missing scope**: findings, or `none`.
- **Verdict**: `pass`, `corrections required`, or `blocked`.
