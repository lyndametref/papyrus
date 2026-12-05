---
name: review-quality
description: "Read-only TECH-001 quality gate for one implemented task: formatting, style, Clippy, error handling, ownership, safety, complexity, growth, and duplication."
---

# Review Quality

Procedure for the `quality-gatekeeper` agent. TECH-001 is the normative source for Rust quality. This skill checks it; it never fixes it.

Read Papyrus records with the `papyrus` CLI; never edit them. Use `papyrus task view <TASK-ID> --json`, `papyrus milestone view <MS-ID> --json`, and `papyrus tech-spec view <TECH-ID> --json` (plus the appropriate `view` command for each referenced record). If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

## Inputs

- The task ID and its implementation scope.
- The `TECH-001` record and its referenced policy records.
- The changed Rust code and tests under `apps/`.
- The implementer's evidence, used only as a pointer to what to verify, never as proof.

## Procedure

### 1. Delimit the change set

1. Run `git status --short` and `git diff --name-only` from the repository root.
2. Read `git diff` for every changed Rust file and every untracked file that belongs to the task.
3. Changes from earlier tasks already marked `Done` are outside this review's quality scope unless the current task touched the same code.
4. If the change set cannot be attributed to the task, stop and report `blocked`.
5. Record the reviewed files.

### 2. Read the code

1. Use `papyrus tech-spec view <TECH-ID> --json` to read `TECH-001` and any policy record it references.
2. Read every changed file in full, plus the surrounding module and the nearest tests.
3. Note the public surface added or changed.
4. Identify every fallible operation, ownership decision, state model, and function that may exceed the complexity gate.

### 3. Run the quality gates

Run from `apps/` and record the exact outcome:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace
cargo build --workspace
```

A command that cannot run is a failed gate, not an assumption. Do not run `cargo fmt` (it writes); only check.

Then run the duplication metric from the repository root:

```bash
bash .opencode/scripts/duplication.sh --root apps --git-changed --min-lines 6 --max-percent 5 --max-block 10 --json
```

- `--git-changed` scopes the percentage to changed Rust files while comparing them against the whole tree, so a copy of an existing block is detected.
- Record `duplicated_lines`, `duplication_percent`, `longest_block_lines`, and `blocks` from the JSON.
- The metric is never assumed: a missing script, an unreadable file, or exit code 2 is a failed gate. Exit code 1 means the gate failed and the JSON is still valid evidence.

Then run the complexity metric from the repository root:

```bash
bash .opencode/scripts/complexity.sh --root apps --json
```

- Record every function's cyclomatic, cognitive, and length values, plus the highest values.
- Apply the TECH-001 complexity bands in step 4; the script calculates metrics only and makes no verdict.
- A missing tool or read error is a failed gate and must be recorded.

### 4. Check the TECH-001 gates

#### Formatting and style

- `cargo fmt --check` passes.
- Indentation is four spaces and tabs are not used.
- The line width is 100 where practical and multiline lists end with a trailing comma.
- Naming follows the guide: `snake_case` for modules, functions, and variables; `CamelCase` for types, traits, and enums; `UPPER_SNAKE_CASE` for constants and statics; short lowercase lifetimes.
- Imports are grouped and sorted; a wildcard import appears only for a prelude or a test module.
- Every public item has `///` documentation, with `# Errors`, `# Panics`, and `# Safety` sections where they apply.
- `cargo clippy` reports no new warning in the changed code. An `allow` is local and justified in a comment at the site.

#### Pitfalls

- No `unwrap()`, `expect()`, or `panic!` is used as error handling.
- No clone, `Rc<RefCell<_>>`, or global mutable state was added to satisfy the borrow checker.
- No deep `if`/`match` nesting.
- No closed state set is encoded in strings or booleans.

#### Error handling

- A fallible operation returns `Result`; `?` propagates the error.
- `unwrap()`, `expect()`, and `panic!` appear only for a programmer invariant, with a message that names the invariant.
- No error is swallowed; it is propagated or converted at an application boundary.

#### Ownership and safety

- Borrowing is preferred to cloning. Every clone has a lifetime or ownership reason, not a borrow-checker workaround.
- Plain ownership and borrowing are preferred over `Rc<RefCell<_>>` or global mutable state.
- The code is safe Rust unless the task explicitly requires `unsafe`.
- Every `unsafe` block has a `// SAFETY:` comment that states its invariant.

#### Short code and complexity

- Each function has one responsibility and few branches; short does not mean a dense one-liner.
- Early returns and guard clauses replace nested `if` or `match`.
- Iterators and combinators replace manual index loops; no indexing where the index can be out of bounds.
- An enum represents a state or a closed set of variants.
- Cyclomatic complexity is at most 10, cognitive complexity at most 15, and function length at most 40 lines.
- A medium-band function (cyclomatic 11-15, cognitive 16-25, length 41-80) has a written justification in the implementation report or at the site; without one, the gate fails.
- The public surface is minimal; a helper not needed outside its module is private.

#### Growth and duplication

- No changed production file that is already over 600 lines grew further; the new responsibility was extracted into a submodule.
- No new production file exceeds 400 lines and no integration-test file exceeds 400 lines.
- A task did not add more than 200 net production lines or 300 net test lines to one file without an explicit task split.
- Every field, key, command, or variant set is declared once; no parallel list is used by parse, validate, serialize, or edit dispatch.
- No fixture or literal is duplicated more than twice; shared test support is in `tests/common/mod.rs` or a `#[cfg(test)] mod test_support`.
- No speculative type, variant, or unimplemented command branch was added; every `#[allow(dead_code)]` has a task ID and a removal condition.
- A set/unset, load/save, or render pair shares one locator or formatter.
- The duplication metric passes: changed-file duplication is at most 5% and no duplicated block exceeds 10 lines.
- Every reported block is removed or justified in the implementation report as required domain variation.

### 5. Classify findings

Use severity:

- `blocker` — the code does not build, tests fail, or the design is unsafe.
- `high` — a mandatory TECH-001 rule is violated, or a function is in the high or blocker complexity band.
- `medium` — a medium-band complexity function without justification, a new Clippy warning, a local style violation, or a violated growth or duplication gate.
- `low` — a non-blocking improvement.

Every finding records the file and line, the violated rule, the evidence, and the required correction. Do not edit the code.

### 6. Decide the quality verdict

Return `pass` only when:

- all four commands pass;
- every mandatory TECH-001 gate passes;
- every growth and duplication gate passes;
- no `blocker`, `high`, or `medium` finding remains;
- every medium-band complexity function has a written justification.

Return `corrections required` for any remaining `blocker`, `high`, or `medium` finding; `low` findings are advisory. Return `blocked` when the change set or evidence cannot be read or verified.

## Report

Return:

- **Task**: ID and title.
- **Reviewed files**.
- **Commands**: command -> pass/fail and the relevant output.
- **Gates**: formatting/style, Clippy, errors, ownership/safety, complexity, public surface, growth, duplication.
- **Complexity metrics**: highest cyclomatic complexity with function and file:line; highest cognitive complexity with function and file:line; every medium-band function and its justification.
- **Growth**: per-file lines before -> after, duplicated fixtures or registries, and speculative scaffolding.
- **Duplication metric**: duplicated lines, percentage, longest block, block locations, and any justified block.
- **Findings**: severity | file:line | rule | evidence | required correction.
- **Verdict**: `pass`, `corrections required`, or `blocked`.
