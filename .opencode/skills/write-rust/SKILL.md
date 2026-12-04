---
name: write-rust
description: Implement one scoped Rust change in Papyrus with test-driven development, then refactor against the four Beck design rules and the TECH-001 Rust quality rules.
---

# Write Rust

Procedure for the `rust-dev` agent. TECH-001 is the normative Rust quality source; its rules are applied while writing each behavior, not checked afterwards as a separate list.

## Inputs

- The scoped change: task ID, requirement IDs, and the requested behavior.
- The applicable requirements, NFRs, technical specifications, and test cases.
- The current source under `apps/`.
- The build system: workspace `apps/Cargo.toml`, `apps/rustfmt.toml`, and `apps/rust-toolchain.toml`.

## TDD cycle

Repeat this cycle for one behavior at a time:

1. **Red** — Write one small test that describes the next behavior. Run it and confirm it fails for the right reason.
2. **Green** — Write the minimum production code that makes the test pass, applying the Rust rules in step 5 as you write. Add no behavior the test does not require.
3. **Refactor** — With all tests green, improve the design against the four Beck rules and the Rust rules in step 6. Run the tests after each refactor step.
4. **Repeat** — Take the next behavior through a new red-green-refactor cycle.

Rules:

- Never write production code before a failing test, unless the change is non-logic (documentation, configuration, or an asset).
- One behavior per cycle. Keep each test small, independent, and named after behavior: `should_<expected>_when_<condition>`.
- A test that has never failed is not yet a test. Verify the red step.
- In Rust, a first red may be a compile error because the API does not exist. Add only the minimal signature or stub needed to compile, then confirm the failure is the expected assertion, not an unrelated compile or setup error.
- Keep tests deterministic and fast. Avoid real network, clock, or filesystem access unless the behavior requires it; use fakes or seams.
- Refactor only while green. Stop when the four design rules and the Rust rules in steps 5 and 6 hold.
- Do not weaken, skip, or delete an existing test to make the change pass.

## Procedure

### 1. Confirm the scope

1. Restate the change in one sentence and list the affected crates and layers.
2. Resolve the task, requirements, specifications, and test cases through Papyrus reads or the provided context.
3. If the scope, expected behavior, or an error path is ambiguous, ask one focused question and stop.
4. Do not extend the scope with unrequested features, renames, dependencies, or public API changes. Consolidation of code you touch is required by step 7b, not scope creep.

### 2. Read the code and establish a green baseline

1. Read the module, its call sites, and the nearest tests.
2. Match the existing naming, module layout, ownership patterns, and error type conventions.
3. Run the relevant existing tests before changing anything. If the baseline is already red for an unrelated reason, stop and report.
4. Identify the smallest behavior to test first and the lowest test level that exercises it.

### 3. Plan the first test

1. Choose the test level:
   - **Unit**: domain logic, use cases, pure functions. Prefer this level.
   - **Integration**: adapters, repositories, serialization, real dependencies with faked externals.
   - **End-to-end**: only critical flows, derived from the provided test-case artifacts.
2. State the behavior, the input, and the expected output or error.
3. Cover the edge cases required by the sources: empty or zero inputs, boundaries and off-by-one, error and failure paths, and concurrency or ordering where relevant. Add a regression test for every bug fixed.
4. Put unit tests beside the module under `#[cfg(test)]`; put cross-crate behavior in the existing integration-test location.
5. Test through the public surface where practical; do not test private details only.
6. Search for an existing fixture or helper before writing one. Reuse or extend it.
7. A fixture or literal is repeated at most twice. Move it to `tests/common/mod.rs` (integration tests) or a `#[cfg(test)] mod test_support` (unit tests). Do not copy `TestDir`, baseline YAML, or runner helpers.
8. Prefer a unit test beside the module. Use an integration test only across a crate or process boundary.

### 4. Red

1. Write the test first.
2. Run only the relevant test, then confirm:
   - it fails;
   - it fails on the intended assertion or missing behavior;
   - it does not fail on a typo, an unrelated compile error, or broken setup.
3. If the test passes immediately, the behavior already exists or the test is wrong. Stop and investigate; do not proceed to implementation.

### 5. Green

Write the minimum production code that makes the red test pass. Apply these rules while writing:

**Errors.** A fallible operation returns `Result`; propagate with `?`. Reserve `unwrap()`, `expect()`, and `panic!` for a programmer invariant, with a message that names the invariant. Never swallow an error: propagate it or convert it at an application boundary. Add or update the error variant instead of collapsing distinct failures into one message.

**Ownership.** Borrow before cloning. A clone is justified by a lifetime or ownership need, not by a borrow-checker workaround. Prefer plain ownership and borrowing to `Rc<RefCell<_>>` or global mutable state, and do not introduce interior mutability to avoid restructuring the code. Stay in safe Rust. If `unsafe` is explicitly required, write a dedicated design and a `// SAFETY:` comment that states its invariant.

**Shape.** Model a state or a closed set of variants with an `enum`, never with strings or booleans. Use early returns and guard clauses instead of nested `if` or `match`. Prefer iterators and combinators to manual index loops, and never index where the index can be out of bounds. Keep one responsibility and few branches per function; short means clear, not a dense one-liner.

**Single source of truth.** A set of keys, fields, commands, or variants is declared once and consumed everywhere. Do not add a parallel list to parse, validate, serialize, and edit dispatch. Adding one field must touch one declaration. If two lists already exist, consolidate before adding a third.

**Size.** Keep cyclomatic complexity at most 10, cognitive complexity at most 15, and function length at most 40 lines. A medium-band function (cyclomatic 11-15, cognitive 16-25, length 41-80) needs a written justification in the report. Do not write high or blocker-band functions.

**Budget.** These limits apply to the whole change, not only to one function:

- A production file that is already over 600 lines must not grow. Extract the touched responsibility into a submodule before adding behavior.
- A new production file stays at or below 400 lines.
- An integration-test file stays at or below 400 lines; split it by feature.
- A task adds at most 200 net production lines and 300 net test lines to one file. If it cannot, stop and report that the task must be split.
- Any file that crosses a limit needs an explicit split in the same task, not a justification in the report.

**Names and surface.** Use `snake_case` for modules, functions, and variables; `CamelCase` for types, traits, and enums; `UPPER_SNAKE_CASE` for constants and statics; short lowercase lifetimes. Group and sort imports, and use a wildcard import only for a prelude or a test module. Keep the public surface minimal and leave a helper private unless an outside module needs it. Put `///` documentation on every public item, with `# Errors`, `# Panics`, and `# Safety` sections where they apply.

**Layout.** Use four spaces and no tabs, a line width of 100 where practical, and a trailing comma in multiline lists. Format with `rustfmt` and its default configuration as you write.

Do not add speculative structure or behavior for later tests. Run the new test and the nearest existing tests until green. Do not refactor yet.

### 6. Refactor

Refactor only with green tests, in small steps, rerunning the tests after each step. The goal is the four Beck design rules, in priority order.

1. **Passes the tests** — all tests, not only the new one.
2. **Reveals intention** — names and structure make the purpose clear without a comment that explains what the code does.
3. **No duplication** — no repeated logic, including hidden duplication. Resolve a deliberate trade-off explicitly; do not hide it.
4. **Fewest elements** — the fewest types, functions, modules, and parameters that satisfy the first three rules. Remove speculative structure.

If two rules conflict, passes-the-tests wins, then use judgement in favour of the reader (Beck: empathy wins over a strict metric).

While refactoring, keep the error, ownership, shape, size, naming, documentation, and layout rules from step 5 in force. Remove duplication by extracting a private helper or type only when it clarifies intent; do not introduce `Rc<RefCell<_>>`, a global, or a clone to share state. Keep new public items documented and the public surface minimal. Run `cargo fmt` after each structural change so formatting never accumulates as a final task.

### 7. Repeat

Take the next behavior through steps 3 to 6. Keep each cycle focused on one behavior. Refactor earlier code only when the new behavior exposes duplication or a design problem.

### 7b. Consolidate before verifying

After the last behavior is green, inspect the whole change for growth:

1. A key, field, or variant set encoded in more than one place is collapsed to one declaration consumed by parse, validate, serialize, and edit dispatch.
2. A set/unset, load/save, or render pair shares one locator or formatter.
3. A duplicated test fixture or literal is extracted to the shared host.
4. Speculative scaffolding, `#[allow(dead_code)]`, and unimplemented command branches are deleted.
5. A touched production file over the budget is split into submodules.
6. Run the full test suite after each consolidation step.

Do not report a budget overrun as a justification; split the code or stop and ask for the task to be split.

### 8. Verify

Run from `apps/`:

```bash
cargo fmt
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace
cargo build --workspace
```

Rules:

- `cargo fmt --check` must pass.
- `cargo clippy` must report no new warning. Fix the warning; if an `allow` is unavoidable, keep it local and justify it in a comment at the site.
- `cargo test --workspace` must pass, including every test that was red before its implementation.
- `cargo build --workspace` must pass.
- Report the exact commands and their outcome. Do not claim verification that was not run.

### 9. Self-review

Confirm before reporting:

- [ ] Every new behavior had a test that failed first for the right reason.
- [ ] Production code contains no behavior beyond what a test requires.
- [ ] The four Beck design rules hold after the final refactor.
- [ ] Tests cover normal, error, and required edge cases; bug fixes have regression tests.
- [ ] No production file grew past its budget; every new production file is at most 400 lines.
- [ ] Every field, key, or command set is declared once.
- [ ] No fixture or literal is duplicated; shared test support lives in the standard host.
- [ ] No speculative type, variant, or `allow(dead_code)` was added.
- [ ] `cargo fmt --check`, `cargo clippy`, `cargo test`, and `cargo build` pass.
- [ ] No file outside `apps/` was edited.

## Report

Return:

- **Scope**: task and requirement IDs, one-sentence behavior.
- **TDD evidence**: behaviors in cycle order, with the red reason and the test that proved each one.
- **Changes**: files and modules touched, with the ownership and error-handling choice.
- **Refactor**: how each Beck rule was satisfied, including any remaining duplication or trade-off.
- **Tests**: added or updated tests, their level, and what they cover.
- **Verification**: exact commands and pass/fail for each.
- **Complexity**: gate result per changed function; justification for any medium-band function.
- **Budget**: per-file lines before -> after, and where each split landed.
- **Duplication**: sets consolidated and the single source of truth for each.
- **Deviations**: approved exceptions, or `none`.
- **Open questions**: or `none`.

## Stop conditions

Stop and report when:

- the scope, expected behavior, or an error path is missing or ambiguous;
- a required technical specification or test case cannot be found;
- the requirements, specifications, and test cases contradict each other;
- the baseline test suite is already red for an unrelated reason;
- a behavior cannot be tested first and no explicit exception was given;
- a test passes before the implementation, or fails for the wrong reason and cannot be corrected;
- the change needs an `unsafe` block without a design;
- the change would exceed the medium complexity band;
- the change requires editing outside `apps/` or changing the toolchain, edition, or workspace layout;
- a verification command fails and the cause is outside the scoped change;
- Papyrus or the build system returns an unexpected result.
