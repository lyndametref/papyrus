---
name: papyrus-for-requirement
description: Papyrus CLI rules for glossary terms, context maps, and atomic requirement records.
---

# Papyrus for Requirement

## Write rule

- Papyrus owns every GLO, REQ, and NFR document.
- Use `papyrus glossary`, `papyrus req`, or `papyrus nfr` for every change.
- The only normal file is `docs/requirements/context-map.md`; edit it directly. Never edit another file.
- If Papyrus cannot express the change, stop and report it.

## Families

| Kind | Prefix | Directory | ID |
| --- | --- | --- | --- |
| Glossary term | `GLO` | `docs/glossary/` | `GLO-001` |
| Business or functional requirement | `REQ` | `docs/requirements/business/` | `REQ-001`, `REQ-001.001` |
| Non-functional requirement or constraint | `NFR` | `docs/requirements/non-functional/` | `NFR-001`, `NFR-001.001` |

Glossary documents have no groups.
Use labels such as `domain` and `context:<slug>` for glossary context.
REQ and NFR groups are documents created before their children.

## Glossary commands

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

`--definition` replaces the whole definition.
`--label` and `--reference` append.
`--editor` is interactive; do not use it.

## Requirement commands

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

Use `papyrus nfr` with the same commands for non-functional requirements.
`--group` takes a group ID, not a title.
`--group` is not available on `edit`; choose the group before creation.
`--description` replaces the whole description.
`--label` and `--reference` append.
`--json` is required for reliable ID capture.

## Status and cleanup

- `status` accepts `active`, `draft`, and `verified`.
- `archive` moves a document under `archived/`; use it instead of `delete`.
- `delete --force` is permanent; use it only with explicit approval.
- Run `papyrus check` before reporting completion.
- Do not run `check --fix` without explicit approval.

## Context map exception

`docs/requirements/context-map.md` is a normal Markdown file, not a Papyrus document.
Edit it directly with the normal file tools.
It records contexts, scope, glossary links, boundaries, group IDs, and relationships.
Every other file under `docs/requirements/` and `docs/glossary/` is Papyrus-only.

## Reference

See `references/commands.md` only when exact options or error handling are needed.
