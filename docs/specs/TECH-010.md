---
id: TECH-010
title: "Built-in Record Attributes"
created_date: '2026-11-27T20:35:37Z'
updated_date: '2026-12-05T20:33:26Z'
labels: []
references:
  - REQ-002.001
  - REQ-002.005
  - REQ-002.006
  - REQ-004.001
  - REQ-002.007
  - REQ-002.008
  - REQ-002.009
status: verified
---
# TECH-010 Built-in Record Attributes

## Description
Covers the attributes of the record types that Papyrus defines rather than configures: task, milestone, release, and decision. Document-type attributes come from configuration. Identifiers, statuses, dates, create and edit behavior, archive and delete, command families, and views and lists are separate specifications.

## Task

| Attribute | Rule |
|---|---|
| Title | Required |
| Description | Optional; multiline |
| Acceptance criteria | Repeatable `--ac`; stored as `- #n` bullets in the body; `--remove-ac <n>` removes and renumbers |
| Blocked by | Repeatable task identifiers; `--blocked-by` and `--remove-blocked-by` |
| Milestone | Optional; at most one |
| Labels | Repeatable; free-form classification |
| References | Repeatable; association only; may name any managed record |
| Assignees | List |

- Acceptance criteria are numbered 1..n from 1 in body order; only `- #n` bullets are criteria. Other bullets are preserved and not numbered.
- `--remove-ac <n>` refers to the pre-edit list, rejects 0, negative, non-numeric, and absent numbers, renumbers the remaining criteria 1..n, and cannot be combined with `--ac`.
- A `blocked_by` value must resolve to an existing task. A non-task or dangling value is rejected and writes nothing. A create rejects its own allocated identifier. An edit rejects an addition that creates a cycle containing the added edge; an unrelated pre-existing cycle does not block the edit. Removals apply before additions.
- `blocked_by` is the only task ordering relationship. `references` is association only and never affects readiness or board order.
- Archive, restore, status changes, and unrelated edits preserve `blocked_by` and acceptance criteria.

## Milestone

| Attribute | Rule |
|---|---|
| Title | Required |
| Description | Optional |
| Release | Optional; at most one |
| Acceptance criteria | Repeatable `--ac`; stored as `- #n` bullets in the body; `--remove-ac <n>` removes and renumbers |
| Implement | Repeatable document or decision identifiers; `--implement` and `--remove-implement` |
| Labels | Repeatable |
| References | Repeatable; association only; may name any managed record |

- A milestone acceptance criterion is stored as `- #n <text>` in the body; numbering and removal follow the task rule.
- An `implement` value must resolve to an existing document or decision record. A backlog record or a dangling value is rejected and writes nothing. Removals apply before additions.
- `implement` names goals the milestone fulfills; it is not a task dependency or a general reference.
- Archive, close, reopen, and unrelated edits preserve `implement` and acceptance criteria.
- A release may contain multiple milestones, and each milestone is assigned at most one release.
- A milestone that names a release that no longer exists is a dangling reference reported by `papyrus check`.

## Release

| Attribute | Rule |
|---|---|
| Title | Required |
| Description | Optional |
| Labels | Repeatable |
| References | Repeatable; may name any managed record |

## Decision

| Attribute | Rule |
|---|---|
| Title | Required |
| Decision text | Multiline |
| Context | Multiline |
| Consequences | Multiline |
| Labels | Repeatable |
| References | Repeatable; may name any managed record |
| Superseded by | Optional successor identifier, written only by `supersede` |

- A decision follows the Nygard template: title, decision text, context, and consequences.
- A decision is superseded by at most one successor of the same decision type.

## Shared rules

- Every built-in record type has a required, single-line title.
- Labels are free-form classification and are not restricted by any list.
- A reference may name any managed record and implies no dependency, readiness, precedence, or order.
- Acceptance criteria belong only to tasks and milestones; no document record has a special acceptance-criteria attribute, front-matter key, or command option, and a `## Acceptance criteria` heading in a document body is ordinary content.
- `blocked_by` and `implement` are reserved front-matter keys and are not document fields.
- Legacy `dependencies` and `ordinal` keys already on disk are preserved untouched and ignored.
- These attributes are fixed by Papyrus and are not declared in configuration.
