---
name: papyrus-for-implementation
description: Papyrus command reference for the implementer agent; read every record type and change only task status.
---

# Papyrus for Implementation

This skill owns the Papyrus command syntax used by the `implementer` agent.

`implement` owns scope resolution, readiness, task order, isolation, review handoff, merge, and the allowed status transitions. This skill owns **how to read records and how to write task status**.

Load this skill before any Papyrus command.

## Rules

- Use the `papyrus` CLI for every read and write.
- Never edit Papyrus-managed files directly.
- Read access covers every record type.
- Write access is limited to task status transitions: `papyrus task edit <TASK-ID> --status <status> --json`.
- Use only status values from `statuses` in `papyrus.config.yml`.
- Only the `Done` transition may also carry `--comment` and `--comment-author` as the review evidence required by `implement`.
- Never pass any other task-edit option.
- Never change a task title, description, acceptance criteria, dependencies, ordinal, milestone, labels, references, type, assignee, or documentation.
- Never create, delete, archive, import, or reorder records.
- Use `--json` whenever parsing IDs, metadata, references, dependencies, or record lists.
- Stop and report the exact command and error on an unexpected result.

## Command conventions

All commands accept:

```text
--json
--dir <path>
--config <file>
--no-color
```

Use `--json` for machine-readable output.

## Read any record

Use the record type's `list` and `view` commands:

```bash
papyrus <record-type> list --json
papyrus <record-type> view <ID> --json
```

Record types include:

```text
task
milestone
release
req
nfr
tech-spec
test-case
decision
rule
glossary
ui-spec
ui-mockup
audit
release-reports
request
test-report
use-case
```

Common reads:

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus req view <REQ-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus tech-spec view <TECH-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
```

Search across records:

```bash
papyrus search "<scope text>" --json
```

## Read the implementation scope

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus task list --milestone <MS-ID> --json
```

List tasks by status, label, assignee, or release:

```bash
papyrus task list --status <status> --json
papyrus task list --label <label> --json
papyrus task list --assignee <assignee> --json
papyrus task list --release <REL-ID> --json
```

For a milestone, order tasks by `metadata.ordinal` ascending. Read each task's `metadata.dependencies` and status.

## Read the task contract

Read the task description, scope, `## Blocked by`, metadata, acceptance criteria, references, and owning milestone.

Read every referenced requirement, NFR, technical specification, and test case:

```bash
papyrus req view <REQ-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus tech-spec view <TECH-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
```

## Write task status

The only permitted write is a task status transition:

```bash
papyrus task edit <TASK-ID> --status <status> --json
```

Mark a reviewed task `Done` with the review evidence required by `implement`:

```bash
papyrus task edit <TASK-ID> \
  --status Done \
  --comment "Reviewed by quality-gatekeeper: pass" \
  --comment-author quality-gatekeeper \
  --json
```

- Mark `Done` before the implementer commits the reviewed changes.
- Use the configured in-progress and done status names.
- The `Done` transition may carry only the review comment and author.
- Do not pass any other `task edit` option.

## Field semantics

| Field | Use |
| --- | --- |
| `status` | The only writable task field; values come from project configuration |
| `metadata.dependencies` | Tasks that must be `Done` before this task is ready |
| `metadata.ordinal` | Execution order inside a milestone; lower runs first |
| `metadata.release` | Release that owns a milestone |
| `acceptance_criteria` | Criteria the implementation must satisfy |
| `references` | Requirements, NFRs, specs, test cases, decisions, and rules in scope |

## Stop on Papyrus errors

Stop and report the exact command and error when:

- `view` cannot find a record;
- a search matches zero records or more than one record for the requested scope;
- a dependency references a missing task;
- a status is not in the configured status list;
- the output does not match the intended record;
- a command would modify anything other than task status.
