---
name: papyrus-for-verification
description: Papyrus command reference for the quality-gatekeeper agent; read review and verification scope, policy records, and release versions, and record an accepted verification audit.
---

# Papyrus for Verification

This skill owns the Papyrus command syntax used by the `quality-gatekeeper` agent for task review, scope review, quality review, verification, and release audit recording.

`review-quality`, `review-scope`, `verify`, and `release` own their procedures, checks, findings, and verdicts. This skill owns **how to read Papyrus records and how to record the accepted verification audit**.

Load this skill before any Papyrus command.

## Rules

- Use the `papyrus` CLI for every read.
- Never edit Papyrus-managed files directly.
- Review and verification reads are read-only: never create, edit, archive, or delete records, and never change a record status.
- The only write is one verification audit record, created only after the user accepts a `pass` verdict.
- The `verify` skill commits and merges that audit record as a Git operation. That is outside this skill and writes no Papyrus record.
- Use `--json` whenever parsing IDs, metadata, references, dependencies, or record lists.
- Read the complete body of every record in scope.
- Stop and report the exact command and error when a record is missing, ambiguous, or unexpected.

## Command conventions

All commands accept:

```text
--json
--dir <path>
--config <file>
--no-color
```

Use `--json` for machine-readable output.

## Resolve the scope

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus release view <REL-ID> --json
papyrus search "<scope text>" --json
```

Restrict a search to one record type when useful:

```bash
papyrus search "<scope text>" --type task --json
papyrus search "<scope text>" --type milestone --json
papyrus search "<scope text>" --type release --json
```

Rules:

- A search must resolve to exactly one task, milestone, or release.
- A release contains the milestones from `papyrus milestone list --json` whose `metadata.release` equals the release ID.
- A milestone contains the tasks from `papyrus task list --milestone <MS-ID> --json`.
- A task is a single-task scope.

## Read the task contract

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
```

Read the task description, metadata, acceptance criteria, references, and dependencies. Read the owning milestone for context.

## Read scope contents

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus release view <REL-ID> --json
papyrus task list --milestone <MS-ID> --json
papyrus milestone list --json
papyrus release list --json
```

Use the list commands to find incomplete records and to confirm the declared scope. Read each returned record with its `view` command.

## Read policy and scope context

```bash
papyrus tech-spec view <TECH-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus req view <REQ-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
```

Read every record referenced by the task, milestone, or release in scope.

## Read the release version baseline

```bash
papyrus release list --json
papyrus release view <REL-ID> --json
```

Use the highest version on a record with the `released` label. Never infer, write, or change a version.

## Record the accepted verification audit

Create exactly one audit record after the user accepts a `pass` verdict:

```bash
papyrus audit create \
  --title "Verification audit <SCOPE-ID>" \
  --audit-type verification \
  --reference <SCOPE-ID> \
  --content - \
  --json <<'EOF'
<accepted verification report>
EOF
```

Then set its status:

```bash
papyrus audit status <AUD-ID> issued --json
```

Rules:

- Create the record only after explicit user acceptance of a `pass` verdict.
- Use audit type `verification` and reference the verified task, milestone, or release.
- Put the full accepted report in `--content`, including scope, baseline, verdict, findings by category and criticality, executable RC version, metrics, and limitations.
- Set the status to `issued`.
- Never overwrite an existing audit record. A later accepted verification creates a new record.
- Audit creation and its `issued` status are the only Papyrus writes allowed by this skill. The Git commit and merge belong to `verify`.

## Field semantics

| Field | Use |
| --- | --- |
| `status` | Scope completeness; a task must be `Done` before verification |
| `metadata.release` | Release ID that owns a milestone |
| `metadata.dependencies` | Blocking task edges |
| `labels` | Released and scope labels |
| `references` | Requirements, NFRs, specs, test cases, decisions, and rules in scope |
| `acceptance_criteria` | The criteria a task or milestone must prove |

## Stop on Papyrus errors

Stop and report the exact command and error when:

- `view` cannot find a record;
- a search matches zero records or more than one record;
- a record references a missing milestone, task, or policy record;
- the output does not match the intended record;
- the user has not accepted the verification;
- `audit create` returns no ID;
- a command would modify anything other than the accepted verification audit.
