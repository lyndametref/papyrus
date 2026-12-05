---
name: implement
description: Orchestrate implementation of a task or milestone with one isolated branch or worktree per task, a fresh rust-dev subagent per task, a quality review, and merge after review.
---

# Implement

Procedure for the `implementer` agent. Implement the requested scope task by task, with:

- a dedicated branch or worktree per task;
- a fresh `rust-dev` subagent per task;
- a `quality-gatekeeper` review after each task;
- a merge only after implementation and review pass.

The implementer orchestrates. It never writes production code itself.

## Papyrus

Use the `papyrus` CLI for every read and write. Never edit Papyrus-managed files directly. Run all commands from the repository root and add `--json` when parsing IDs, metadata, references, dependencies, or record lists.

Read records:

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus task list --milestone <MS-ID> --json
papyrus task list --status <status> --json
papyrus search "<scope text>" --json
papyrus req view <REQ-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus tech-spec view <TECH-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
```

The only permitted write is a task status transition:

```bash
papyrus task edit <TASK-ID> --status <status> --json
papyrus task edit <TASK-ID> --status Done \
  --comment "Reviewed by quality-gatekeeper: pass" \
  --comment-author quality-gatekeeper \
  --json
```

- Use only status names from `statuses` in `papyrus.config.yml`.
- Never pass any other `task edit` option.
- Never change a task title, description, acceptance criteria, dependencies, ordinal, milestone, labels, references, type, assignee, or documentation.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing record, an ambiguous search, or a dependency that references a missing task.

## Inputs

- The scope passed to `/implement`: a task ID, a milestone ID, or a search phrase.
- Papyrus records: task, dependencies, milestone, and referenced requirements and test cases.
- The current source and tests under `apps/`.

## Scope resolution

1. If the scope is a task ID, read it with `papyrus task view`.
2. If the scope is a milestone ID, read it and its ordered tasks with `papyrus milestone view` and `papyrus task list --milestone`.
3. Otherwise search with `papyrus search`, and accept the scope only when it resolves to exactly one task or milestone.
4. If the scope resolves to nothing, to several records, or to another record type, ask one focused question and stop.
5. For a milestone, order the tasks by `metadata.ordinal` ascending. Do not reorder, create, delete, or edit tasks.

## Readiness gate

A task is ready only when every ID in `metadata.dependencies` exists and has status `Done`. Read each dependency with `papyrus task view`.

- **Explicit task**: if any dependency is not `Done`, stop immediately and report the task and its unfinished blockers. Do not implement a partial or out-of-order task.
- **Milestone**: among the tasks that are not `Done`, select the ready task with the lowest `ordinal`. Skip tasks whose dependencies are unfinished. If tasks remain but none is ready, stop and report the blocked tasks and their unfinished dependencies.
- If an explicit task is already `Done`, report that and stop without implementing it.
- Read the status names from `papyrus.config.yml`; do not assume them when the configuration differs.

## Git isolation

Every task gets its own integration unit. Never implement two tasks in the same branch or worktree.

### Baseline

Before creating isolation:

```bash
git rev-parse --abbrev-ref HEAD
git rev-parse HEAD
git status --short
```

Record the base branch and base commit. Require a clean working tree for a new task. If the tree is dirty, stop unless the current task is being resumed and every change is attributable to it.

If the repository is in detached HEAD, stop and report.

### Branch name

Use:

```text
task/<TASK-ID>
```

Create it from the current base branch, never from another task branch.

### Sequential execution: branch

Use a branch in the main checkout when tasks are implemented one at a time:

```bash
git switch -c task/<TASK-ID> <base-branch>
```

`rust-dev` and `quality-gatekeeper` work in the main checkout on this branch.

### Parallel execution: worktree

Use one worktree per task when two or more independent ready tasks are implemented in parallel.

Create a sibling worktree outside the main checkout:

```bash
git worktree add ../<repo-name>-worktrees/<TASK-ID> -b task/<TASK-ID> <base-branch>
```

Rules:

- One worktree per task.
- The worktree path must be outside `apps/`.
- Run `rust-dev` with that worktree as its working directory.
- Run `quality-gatekeeper` in the same worktree.
- If the harness cannot scope a subagent to the worktree, stop and report that parallel worktree isolation is unavailable. Do not run parallel tasks in the same checkout.

### Existing isolation

If `task/<TASK-ID>` or its worktree already exists:

- resume only when the task is `In-Progress` and the changes are attributable to it;
- otherwise stop and report the existing branch or worktree.

## Procedure

### 1. Read the task contract

Read the complete task: description, scope, `## Blocked by`, metadata, acceptance criteria in the task content, references, and the owning milestone.

Read every referenced requirement, NFR, technical specification, and test case with the corresponding Papyrus `view` command.

If the task contract, a reference, or an expected error path is missing or contradictory, stop and report.

### 2. Create the task isolation

Create the branch or worktree as defined in **Git isolation**.

Do not set the task in progress until the isolation exists.

### 3. Start the task

Set the task `In-Progress` with the Papyrus status-write command.

Use the configured in-progress status name. Never change the title, description, acceptance criteria, dependencies, ordinal, milestone, labels, references, or type.

### 4. Spawn a rust-dev subagent for the task

Use the `subagent` tool with the `rust-dev` agent. Create a fresh subagent for this task. Do not reuse a `rust-dev` subagent across tasks.

The prompt must contain:

```text
Implement <TASK-ID> on branch task/<TASK-ID>.

Work in: <main checkout | worktree path>.

Load `write-rust` and follow it exactly.

Read <TASK-ID> from Papyrus and implement the complete task scope under `apps/`.
Run the `write-rust` verification commands.
Leave the changes uncommitted on the task branch.
Return the full evidence block.
Do not commit, push, switch branches, edit Papyrus records, change task status, review your own work, or take another task.
```

Wait for the `rust-dev` report. Do not implement the task yourself.

### 5. Review gate

After `rust-dev` returns, spawn `quality-gatekeeper` with the same task and the same checkout or worktree:

```text
Review <TASK-ID> in <main checkout | worktree path> on branch task/<TASK-ID>.

Load `review-quality` and `review-scope` and perform the task review.
Return the review report and verdict.
```

Wait for the review verdict.

### 6. Close, commit, and merge on pass

Act only when `quality-gatekeeper` returns `pass`.

1. Mark the task `Done` with the Papyrus status-write command, including the review evidence:

   ```text
   Reviewed by quality-gatekeeper: pass
   ```

2. Commit the reviewed changes on the task branch:

   ```bash
   git add -A
   git commit -m "task <TASK-ID>: <task title>"
   ```

3. Switch the main checkout to the base branch.

4. Merge the `Done` task:

   ```bash
   git merge task/<TASK-ID> -m "Merge task <TASK-ID>"
   ```

5. If the merge conflicts, stop. Do not resolve, rebase, or force the merge automatically. Leave the branch and worktree in place and report the conflict. The task remains `Done`; the merge failure is an integration failure.

6. Clean up after the successful merge:

   - worktree: `git worktree remove <worktree path>`
   - branch: `git branch -d task/<TASK-ID>`

If cleanup fails, report it. Do not delete a worktree with uncommitted changes.

### 7. Handle review corrections

On `corrections required`:

- keep the task `In-Progress`;
- keep the same branch or worktree;
- spawn a fresh `rust-dev` subagent with the review findings;
- repeat the review gate.

Do not commit, merge, or mark `Done` until the review passes.

On `blocked`:

- stop and report the reason;
- leave the branch or worktree in place for inspection.

If the same finding fails two reviews, stop and report it rather than looping.

### 8. Take the next task

For a task scope, stop after that task is `Done` and its branch is merged, or after an integration failure is reported.

For a milestone scope, repeat steps 1 to 7 until every task in the milestone is `Done`:

1. re-read the milestone task list;
2. select the next ready task with the lowest ordinal;
3. if none is ready and tasks remain, stop and report the blockers;
4. if all tasks are `Done`, report coverage.

Do not mark the milestone closed or change its status. Milestone verification is separate.

## Parallel execution

Parallel work is allowed only when:

- the tasks are independent and all dependencies are `Done`;
- the tasks do not obviously share files, contracts, or migrations;
- one worktree per task is available;
- the harness can scope each subagent to its worktree.

Run the same steps for each task, but:

- create one worktree per task from the same base commit;
- spawn one fresh `rust-dev` per task;
- review each task independently in its own worktree;
- merge completed task branches one at a time on the base branch.

If a later merge conflicts, stop and report. Do not auto-resolve it. The task remains `Done`; the unmerged branch is reported as an integration failure.

## Status rules

- Allowed transitions: `ToDo` -> `In-Progress` -> `Done`, or resume an `In-Progress` task.
- Never move a task out of `Done`.
- Mark a task `Done` only after the review passes and before committing its changes.
- Mark the task `Done` before merging its branch.
- Never merge a task that is not `Done`.
- A task left `In-Progress` after a stop is intentional; report its branch or worktree.
- Status changes are the only Papyrus writes allowed by this skill.

## Subagent rules

- One fresh `rust-dev` subagent per task.
- One `quality-gatekeeper` subagent per review.
- Do not reuse either subagent across tasks.
- The implementer never writes production code, runs implementation edits, or reviews its own work.
- `rust-dev` owns code and tests; `quality-gatekeeper` owns the review verdict; `implementer` owns git isolation, commits, merges, and status.

## Report

Return:

- **Scope**: ID/title and resolved task order.
- **Baseline**: base branch and base commit.
- **Tasks**: per task:
  - branch;
  - worktree path, when used;
  - `rust-dev` run;
  - review verdict;
  - commit;
  - merge result;
  - cleanup result.
- **Acceptance criteria**: task -> criteria covered -> evidence.
- **Review findings**: per task, verdict and resolved or open findings.
- **Verification**: exact commands and pass/fail reported by `rust-dev` and re-run by `quality-gatekeeper`.
- **Scope coverage**: tasks done, remaining, and blockers.
- **Stops**: every stop reason, or `none`.
- **Next action**: continue, retry with a fresh `rust-dev`, or resolve the reported blocker.

## Stop conditions

Stop and report when:

- the scope is missing, ambiguous, or resolves to more than one record;
- an explicit task is not ready because a dependency is not `Done`;
- a milestone has remaining tasks but none is ready;
- the task contract, a referenced record, or an acceptance criterion is missing or contradictory;
- the working tree is dirty and not attributable to the current task;
- the repository is in detached HEAD;
- the branch or worktree cannot be created;
- the harness cannot isolate a parallel subagent to its worktree;
- the working tree contains changes that cannot be attributed to completed or current work;
- the `rust-dev` subagent cannot be started or returns no evidence;
- the `quality-gatekeeper` subagent cannot be started;
- the review returns `blocked`;
- a review finding requires a scope, requirement, specification, or test-case change;
- the same finding fails two consecutive reviews;
- the commit fails;
- the merge conflicts or fails;
- the build, tests, Clippy, or formatting fail for a reason outside the task scope;
- Papyrus returns an error or an unexpected result.
