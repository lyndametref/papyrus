---
name: papyrus-for-planning
description: Papyrus command reference for the planner agent; read planning context and create the milestone and atomic tasks without editing managed files directly.
---

# Papyrus for Planning

This skill owns the Papyrus command syntax used by the `planner` agent.

`plan-scope` owns the planning decisions, coverage gate, slicing rules, templates, and validation. This skill owns **how to read and write Papyrus records**.

Load this skill before any Papyrus command.

## Rules

- Use the `papyrus` CLI for every read and write.
- Never edit Papyrus-managed files directly.
- Use `--json` whenever parsing IDs, metadata, references, dependencies, or task lists.
- Use `--description -` and stdin for multiline milestone and task descriptions.
- Repeat `--reference` for every traced record.
- Repeat `--ac` for every acceptance criterion.
- Repeat `--depends-on` for every blocking task.
- Repeat `--label` for multiple labels.
- In task descriptions, do not duplicate `--ac`, `--reference`, `--milestone`, `--ordinal`, `--label`, `--assignee`, `--release`, or `--type` values.
- The task description mirrors dependencies only through the required `## Blocked by` section, and that section must match `--depends-on` exactly.
- The milestone coverage matrix is planning evidence; its IDs must match the records attached through `--reference`.
- Do not create or edit requirements, NFRs, technical specifications, test cases, decisions, rules, glossary entries, UI specifications, or mockups.
- Do not archive or delete records during planning.
- Do not create releases. Read an existing release only when the planning scope names one.
- Do not set `--assignee` unless the planning scope explicitly names an owner.
- Use only the task type and labels specified by `plan-scope`.
- Stop and report when Papyrus returns an error or an unexpected result.

## Command conventions

All commands accept:

```text
--json
--dir <path>
--config <file>
--no-color
```

Use `--json` for machine-readable output. A successful create returns an object with the new ID:

```json
{"id":"TASK-001"}
```

## Discovery

List the records needed to resolve the planning scope.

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
```

Search across tasks, milestones, releases, decisions, and documents:

```bash
papyrus search "<scope text>" --json
```

Restrict search to a record type when useful:

```bash
papyrus search "<scope text>" --type task --json
papyrus search "<scope text>" --type milestone --json
```

## Reading records

Read the complete body of every record in the resolved documentation scope.

```bash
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
```

List tasks inside one milestone:

```bash
papyrus task list --milestone <MS-ID> --json
```

List tasks by status, label, assignee, or release:

```bash
papyrus task list --status <status> --json
papyrus task list --label <label> --json
papyrus task list --assignee <assignee> --json
papyrus task list --release <REL-ID> --json
```

## Create the milestone

Create exactly one milestone per planning session.

Milestones have no `--ac` option. Put milestone acceptance criteria in the milestone description, using `MILESTONE-TEMPLATE.md`.

```bash
papyrus milestone create "<scope title>" \
  --description - \
  --reference <REQ-ID> \
  --reference <NFR-ID> \
  --reference <TECH-ID> \
  --reference <TC-ID> \
  --json <<'EOF'
<populate from skills/plan-scope/references/MILESTONE-TEMPLATE.md>
EOF
```

Assign an existing release only when the scope names it:

```bash
papyrus milestone create "<scope title>" \
  --release <REL-ID> \
  --description - \
  --reference <REQ-ID> \
  --json <<'EOF'
<populate from skills/plan-scope/references/MILESTONE-TEMPLATE.md>
EOF
```

Read it back:

```bash
papyrus milestone view <MS-ID> --json
```

Update only when correcting planning output:

```bash
papyrus milestone edit <MS-ID> \
  --description - \
  --reference <REQ-ID> \
  --json <<'EOF'
<populate from skills/plan-scope/references/MILESTONE-TEMPLATE.md>
EOF
```

## Create atomic tasks

Create tasks in blocker-first order so real blocker IDs exist before dependents are written.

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
<populate from skills/plan-scope/references/TASK-TEMPLATE.md>
EOF
```

Repeat `--depends-on` for every blocker:

```bash
papyrus task create "<task title>" \
  --milestone <MS-ID> \
  --ordinal <n> \
  --depends-on <TASK-001> \
  --depends-on <TASK-002> \
  --reference <REQ-ID> \
  --reference <TECH-ID> \
  --reference <TC-ID> \
  --ac "<criterion>" \
  --description - \
  --json <<'EOF'
<populate from skills/plan-scope/references/TASK-TEMPLATE.md>
EOF
```

Read every task back:

```bash
papyrus task view <TASK-ID> --json
```

List all tasks in the milestone:

```bash
papyrus task list --milestone <MS-ID> --json
```

## Correct planning output

Use `papyrus task edit` for a task correction:

```bash
papyrus task edit <TASK-ID> \
  --description - \
  --depends-on <TASK-ID> \
  --reference <REQ-ID> \
  --reference <TECH-ID> \
  --reference <TC-ID> \
  --ac "<criterion>" \
  --json <<'EOF'
<populate from skills/plan-scope/references/TASK-TEMPLATE.md>
EOF
```

`--ac`, `--reference`, and `--depends-on` add values; they do not replace existing ones. Read the task back and do not repeat a value that is already present.

Use `papyrus milestone edit` for a milestone correction:

```bash
papyrus milestone edit <MS-ID> \
  --description - \
  --reference <REQ-ID> \
  --json <<'EOF'
<populate from skills/plan-scope/references/MILESTONE-TEMPLATE.md>
EOF
```

## Field semantics

| Option | Use |
| --- | --- |
| `--description -` | Multiline milestone/task body from stdin |
| `--ac` | One testable acceptance criterion; repeat for each criterion |
| `--reference` | One traced record; repeat for requirements, NFRs, specs, test cases, decisions, rules, and UI records |
| `--depends-on` | One task that must be completely implemented first; repeat for each blocker |
| `--milestone` | Owning milestone for the task |
| `--ordinal` | Execution order inside the milestone; lower runs first |
| `--label` | `atomic-ticket`, `tracer-bullet`, or another planning label |
| `--assignee` | Omit unless the planning scope explicitly names an owner |
| `--release` | Existing release only; never create one during planning |
| `--type` | Use only the type specified by `plan-scope` |

For tasks, the description is for context only. Do not add an `## Acceptance criteria` or `## References` section: Papyrus stores task acceptance criteria and references in metadata. `## Blocked by` is the single required mirror of `--depends-on`.

For milestones, acceptance criteria belong in the description because milestones have no `--ac` option. Milestone references still belong in `--reference` metadata.

## Validation commands

```bash
papyrus milestone view <MS-ID> --json
papyrus task list --milestone <MS-ID> --json
papyrus task view <TASK-ID> --json
```

Confirm:

- one milestone exists for the session;
- every task belongs to that milestone;
- every `## Blocked by` entry matches `metadata.dependencies`;
- every reference and acceptance criterion is present in metadata;
- the milestone coverage matrix uses the same records attached through `--reference`;
- the task description contains no `## Acceptance criteria` or `## References` section;
- the dependency graph is acyclic;
- no role or layer task exists.

## Stop on Papyrus errors

Stop and report the exact command and error when:

- `view` cannot find a record;
- `create` returns no ID;
- a dependency references a missing task;
- a milestone assignment is missing;
- the output does not match the intended record;
- a command would modify a record outside planning scope.
