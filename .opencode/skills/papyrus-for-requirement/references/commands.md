# Papyrus Command Reference

All Papyrus commands run from the project root.
Use `--json` for machine-readable output.
This project's configuration is `papyrus.config.yml`.
Papyrus owns glossary, REQ, and NFR records; the context map is the only normal file.

## Global options

```text
papyrus [--json] [--dir <path>] [--config <file>] [--no-color] <command>
```

| Option | Meaning |
| --- | --- |
| `--json` | Stable JSON output. Use it for every call. |
| `--dir <path>` | Project directory. Default: current working directory. |
| `--config <file>` | Config file. Default: `papyrus.config.yml` in the project directory. |
| `--no-color` | Disable ANSI colours. |

## Record families

`req` and `nfr` expose the same command set with different prefixes, directories, and statuses.
`glossary` has its own command set and no groups.
Replace `req` with `nfr` as needed.

| Family | Prefix | Directory |
| --- | --- | --- |
| `glossary` | `GLO` | `docs/glossary/` |
| `req` | `REQ` | `docs/requirements/business/` |
| `nfr` | `NFR` | `docs/requirements/non-functional/` |

## `glossary create`

Create a glossary term.

```text
papyrus glossary create [OPTIONS] [TITLE]

Options:
  --title <TITLE>              Term title
  --definition <DEFINITION>    Definition; use "-" for stdin
  --label <LABEL>              Label; repeatable
  --reference <REFERENCE>      Reference; repeatable
  --json                       JSON output
```

Example:

```sh
papyrus glossary create "Superfat" --definition - --label domain --label context:batch-calculation --json <<'EOF'
The share of oils intentionally left unsaponified in a **Batch**.
_Avoid_: excess oil, lye discount
EOF
```

Output:

```json
{"id":"GLO-001"}
```

Glossary has no `create-group`.
Use labels such as `domain` and `context:<slug>` to group terms by context.
The definition must remain one or two sentences and contain no implementation detail.

## `glossary edit`

Update a term definition, title, labels, or references.

```text
papyrus glossary edit [OPTIONS] <ID>

Options:
  --title <TITLE>              Update the term
  --definition <DEFINITION>    Definition; use "-" for stdin
  --label <LABEL>              Label; repeatable
  --reference <REFERENCE>      Reference; repeatable
  --json                       JSON output
```

`--definition` replaces the whole definition.
`--label` and `--reference` append.

## Other glossary commands

```sh
papyrus glossary list --json
papyrus glossary view GLO-001 --json
papyrus glossary status GLO-001 draft --json
papyrus glossary archive GLO-001 --json
```

`status` accepts `active`, `draft`, and `verified`.
Use `archive` instead of `delete`.


## `req create-group`

Create a group document.
A group is a Papyrus requirement document that owns other requirements.

```text
papyrus req create-group [OPTIONS] [TITLE]

Options:
  --title <TITLE>              Document title
  --story <STORY>              User story
  --description <DESCRIPTION>  Description; use "-" for stdin
  --json                       JSON output
  --dir <path>                 Project directory
  --config <file>              Config file
  --no-color                   Disable ANSI colours
```

Example:

```sh
papyrus req create-group "Recipe Management" --description - --json <<'EOF'
Scope: saving, duplicating, versioning, searching, and tagging recipes.
Excludes: batch calculation and ingredient pricing.
EOF
```

Output:

```json
{"id":"REQ-002"}
```

`create-group` does not accept `--group`, `--label`, or `--reference`.

## `req create`

Create a requirement inside an existing group.

```text
papyrus req create [OPTIONS] [TITLE]

Options:
  --title <TITLE>              Document title
  --story <STORY>              User story
  --description <DESCRIPTION>  Description; use "-" for stdin
  --group <GROUP>              Owning group ID
  --label <LABEL>              Label; repeatable
  --reference <REFERENCE>      Reference; repeatable
  --json                       JSON output
  --dir <path>                 Project directory
  --config <file>              Config file
  --no-color                   Disable ANSI colours
```

Example:

```sh
papyrus req create "Duplicate a recipe" \
  --story "As a soap maker, I want to duplicate a recipe so that I can test a variation without changing the original." \
  --description - \
  --group REQ-002 \
  --label functional \
  --label recipes \
  --reference "source:docs/intake/recipes.md" \
  --json <<'EOF'
The system shall create an independent copy of a saved recipe.

Acceptance criteria:
- Given a saved recipe, when the user duplicates it, then a new recipe with the
  same values is stored and the original is unchanged.
- Given the new copy, when the user edits it, then only the copy changes.
EOF
```

Output:

```json
{"id":"REQ-002.001"}
```

Rules:

- `--group` takes the group ID, not the title.
- Create the group first.
- New records are `active` unless changed with `status`.
- `--label` and `--reference` are repeatable.
- `--description -` reads multiline text from stdin.
- `--story` is a single-line string.

## `req list`

List requirement documents in the family, excluding archived records.

```text
papyrus req list [--json] [--dir <path>] [--config <file>] [--no-color]
```

Use JSON for scripted inspection:

```sh
papyrus req list --json
```

## `req view`

View a document, including content and metadata.

```text
papyrus req view [OPTIONS] <ID>
```

Example:

```sh
papyrus req view REQ-002.001 --json
```

Archived records remain viewable by ID even though `list` omits them.

## `req edit`

Update an existing document.
Group membership cannot be changed.

```text
papyrus req edit [OPTIONS] <ID>

Options:
  --title <TITLE>              Update the title
  --story <STORY>              Update the user story
  --description <DESCRIPTION>  Update description; use "-" for stdin
  --label <LABEL>              Label; repeatable
  --reference <REFERENCE>      Reference; repeatable
  --editor                     Open the body in $VISUAL or $EDITOR
  --json                       JSON output
```

Do not use `--editor` in automated workflows.
It opens an interactive editor and bypasses the controlled command path.

Examples:

```sh
papyrus req edit REQ-002.001 --title "Duplicate a saved recipe" --json
papyrus req edit REQ-002.001 --description - --json <<'EOF'
The system shall ...
EOF
papyrus req edit REQ-002.001 --label functional --label recipes --json
```

`--description` replaces the whole description.
`--label` and `--reference` append to the existing lists; they do not replace them.
There is no CLI option to remove a label or reference.
If one was added by mistake, report it and ask before recreating the record.

There is no `--group` option on `edit`.
Choose the group before creation.

## `req status`

Set a document's lifecycle status.

```text
papyrus req status [OPTIONS] <ID> <VALUE>
```

Examples:

```sh
papyrus req status REQ-002.001 draft --json
papyrus req status REQ-002.001 active --json
papyrus req status REQ-002.001 verified --json
```

Valid values for `status`: `active`, `draft`, `verified`.
`archived` is rejected by `status`; use `archive` to move and mark the document.

## `req archive`

Move a document to the family's `archived/` directory and mark it archived.

```text
papyrus req archive [OPTIONS] <ID>
```

Example:

```sh
papyrus req archive REQ-002.001 --json
```

Archived path:

```text
docs/requirements/business/archived/REQ-002.001.md
```

## `req delete`

Delete a document permanently.

```text
papyrus req delete [OPTIONS] <ID>

Options:
  --force   Skip confirmation
```

Example:

```sh
papyrus req delete REQ-002.001 --force --json
```

Prefer `archive`.
Delete only with explicit user approval and awareness that the ID and history are lost.

## `search`

Search records by free text.

```text
papyrus search [OPTIONS] <QUERY>

Options:
  --type <type>    Restrict by record type; repeatable
  --limit <n>      Maximum results
```

Requirement documents are type `doc`:

```sh
papyrus search "superfat" --type doc --json
```

## `check`

Run read-only project diagnostics.

```sh
papyrus check
papyrus check --json
```

Findings include duplicate IDs, self-dependencies, cycles, dangling milestones/releases, frontmatter conflicts, and invalid configuration.
Do not run `check --fix` without explicit approval; it reassigns duplicate IDs and updates references.

## ID and path semantics

- Glossary IDs are flat: `GLO-001`; glossary terms have no groups.
- First requirement group in a family: `REQ-001` or `NFR-001`.
- First child of that group: `REQ-001.001` or `NFR-001.001`.
- Children are numbered per group.
- IDs are generated by Papyrus and are stable.
- Title changes do not change IDs.
- Group membership is set at creation and is not editable.
- Archived files move to `<family-directory>/archived/`.
- Do not construct file paths or IDs manually; capture the `--json` result.

## Common errors

| Error | Meaning | Correct action |
| --- | --- | --- |
| `group not found: Batch Calculation` | A title was passed instead of a group ID | List the family and use the ID |
| `group not found: REQ-999` | The group does not exist | Create it first |
| `not found: REQ-002.001` | Wrong ID, wrong family, or archived | Check `list --json`; view archived IDs directly |
| `unknown status 'draft' for business requirement` | Status not enabled for that family | Use a status from `papyrus.config.yml` |
| `error: ...` | Papyrus rejected the operation | Stop and report; never edit the file directly |

## Context map exception

`docs/requirements/context-map.md` is a normal Markdown file, not a Papyrus document.
It stores the requirement contexts, their scope, glossary links, boundaries, group IDs, and relationships.
Edit it directly with the normal file tools.

## Safety rules

- `list`, `view`, `search`, and `check` are read-only.
- `create`, `create-group`, `edit`, `status`, `archive`, and `delete` are writes.
- Never modify `docs/requirements/**` or `docs/glossary/**` with any other tool.
- The only exception is `docs/requirements/context-map.md`.
- Never use `check --fix` as a repair shortcut without user approval.
- If a required change has no Papyrus command, stop and ask.
