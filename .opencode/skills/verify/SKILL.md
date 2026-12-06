---
name: verify
description: Verify a task, milestone, or release scope for project-defined code quality, licensing compliance, and security, producing an evidence-based read-only verdict.
---

# Verify

Procedure for the `quality-gatekeeper` agent. Verify one scope against the project's own quality, licensing, and security definitions.

The verification is **read-only** on the code and the other managed records: it never fixes code or approves a release. Its only writes are the accepted verification audit record and the closure of an accepted milestone (step 14), and the commit and merge of those records (step 15).

## Papyrus

Use the `papyrus` CLI for every read and for the accepted audit and milestone-close writes. Never edit Papyrus-managed files directly. Run all commands from the repository root and add `--json` when parsing IDs, metadata, references, or record lists.

Read the scope:

```bash
papyrus task view <TASK-ID> --json
papyrus milestone view <MS-ID> --json
papyrus release view <REL-ID> --json
papyrus search "<scope text>" --json
papyrus task list --milestone <MS-ID> --json
papyrus milestone list --json
papyrus release list --json
papyrus tech-spec view <TECH-ID> --json
papyrus nfr view <NFR-ID> --json
papyrus req view <REQ-ID> --json
papyrus test-case view <TC-ID> --json
papyrus decision view <ADR-ID> --json
papyrus rule view <BR-ID> --json
```

A release contains the milestones whose `metadata.release` equals the release ID; a milestone contains its listed tasks; a task is a single-task scope.

Record the accepted verification audit only after the user accepts a `pass` verdict:

```bash
papyrus audit create \
  --title "Verification audit <SCOPE-ID>" \
  --audit-type verification \
  --reference <SCOPE-ID> \
  --content - \
  --json <<'EOF'
<accepted verification report>
EOF
papyrus audit status <AUD-ID> issued --json
```

- Use audit type `verification` and reference the verified task, milestone, or release.
- Never overwrite an existing audit; a later accepted verification creates a new record.

Close the milestone only when the verify scope itself is a milestone:

```bash
# Run only when <SCOPE-ID> is MS-...
papyrus milestone close <MS-ID> --json
```

- The close is conditional on the scope type: run it only for an `MS-...` scope.
- Never run `papyrus milestone close` when the scope is a `TASK-...` or `REL-...`, even if the task or release belongs to a milestone.
- After the audit is `issued`, close the verified milestone (`open -> closed`) and confirm status `closed`. Do not close an already `closed` milestone again.
- Audit creation, its `issued` status, and the conditional milestone closure are the only Papyrus writes allowed by this skill.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing or ambiguous record, or a command that would modify anything other than the accepted verification audit and milestone closure.

## Scope and policy

Accepted scopes: `TASK-...`, `MS-...`, `REL-...`, or a search phrase that resolves to exactly one of those. A milestone or release covers its whole declared scope, not only the last task.

Inputs: the scope from `/verify`; Papyrus task, milestone, and release records; referenced requirements, NFRs, technical specifications, test cases, decisions, and rules; the repository's source, tests, manifests, lockfiles, build files, CI configuration, license files, and policy files; the Git baseline, including tags and the workspace version in `apps/Cargo.toml`.

Read the project's definitions before judging:

- `TECH-001` or the project's equivalent quality specification;
- security and privacy NFRs; licensing and security decisions/ADRs;
- `Cargo.toml`, `Cargo.lock`, workspace manifests, and toolchain files;
- `LICENSE`, `COPYING`, `NOTICE`, `THIRD_PARTY_LICENSES`, or equivalent;
- `deny.toml`, `about.toml`, `.cargo/`, and CI workflows.

A missing required policy makes that dimension `not configured` and returns `blocked` for it. Never invent a license allowlist, security requirement, or quality threshold.

## Procedure

### 1. Resolve the scope

Use the Papyrus read commands above to read the scope record: a task, milestone, release, or search result.

- A search must resolve to exactly one task, milestone, or release. Otherwise ask one focused question and stop.
- A release contains the milestones whose `metadata.release` equals the release ID; a milestone contains the tasks listed for it; a task is a single-task scope.
- Record the resolved scope type. Only an `MS-...` scope is eligible for milestone closure; a `TASK-...` or `REL-...` scope never closes a milestone.

### 2. Establish the baseline

```bash
git rev-parse HEAD
git status --short
```

State the baseline commit, working-tree state, and any user-supplied comparison point. A dirty working tree is verified as-is; report the uncommitted scope and never discard it.

### 3. Check scope completeness

- **Task**: read its acceptance criteria, references, and status; if not `Done`, return `blocked` with the current status.
- **Milestone**: read every task; if any is not `Done`, return `blocked` and list the unfinished tasks.
- **Release**: read every assigned milestone and every task in it; if any milestone or task is incomplete, return `blocked` and list the incomplete records.

Never verify a scope that is not implemented.

### 4. Read the policy and scope context

Use the Papyrus read commands above to read the applicable tech-spec, NFR, requirement, test-case, decision, and rule records. Map every quality, licensing, and security rule that applies to the scope and record the source ID for each rule.

### 5. Code quality

Load `review-quality`; its TECH-001 gates govern the scope's changed or declared code, with the task wording in that skill read as the scope. Run the project's quality commands from the correct working directory:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace
cargo build --workspace
```

Use the project's actual commands when TECH-001 or CI defines different ones. A command that cannot run is a failed gate or an explicit limitation, never a pass.

Cover formatting and style, warnings and lint policy, build and full tests, error handling, ownership, unsafe use and complexity, public API and documentation, and the test coverage required by the scope's test cases. The `review-quality` review must be rerun, not trusted from a report.

### 6. Licensing

Project license: a license file exists; `Cargo.toml` declares `license` or `license-file`; the declaration matches the file; workspace members do not declare conflicting licenses.

Dependency licenses:

```bash
cargo tree --workspace --format "{p} {l}"
```

If `deny.toml` exists, run `cargo deny check licenses`. If another license checker is configured, run its read-only check. With no allowlist or checker, dependency-license policy is `not configured`; do not guess compatibility.

Check dependencies with no declared license, licenses outside the project allowlist, copyleft or other forbidden licenses, vendored or patched dependencies with different terms, required `NOTICE`/attribution/third-party-license files, and required SPDX headers or source-file notices.

### 7. Security

Run the project's configured security checks first, then applicable manual checks if a tool is unavailable (record the limitation):

```bash
cargo audit
cargo deny check advisories
cargo deny check sources
```

- **Secrets**: search tracked files and, when available, recent history for credentials, tokens, private keys, and connection strings. Redact every value in the report; give only the location.
- **Unsafe and risky code**: every `unsafe` block has a `// SAFETY:` justification; the project's `unsafe` policy is respected; FFI, build scripts, and proc-macro boundaries are reviewed when present.
- **Dependencies and supply chain**: known-vulnerable direct and transitive dependencies; unpinned or untrusted sources; build scripts or plugins with unreviewed network or filesystem access; security-relevant dependency configuration.
- **Project security NFRs**: map each applicable security or privacy NFR to evidence. Mark unverified controls `not verified`, not `pass`. Check only the threats and controls the project defines or the scope exposes (typically authentication/authorization, input validation and injection, file/path/command handling, network egress/TLS/certificates, data protection/logging/error leakage, serialization, and platform-specific risks).

### 8. Choose the executable RC version

Run this step only after scope completeness, code quality, licensing, and security pass, with no `blocker` or `high` finding and no failed mandatory gate from steps 3–7. If any prior review fails, do not choose a version or spawn `rust-dev`; record the executable as `not attempted: prior verification failed`; continue to findings and verdict with `corrections required`.

Mandatory for a milestone or release once prior reviews pass. For a task, do it only when the task produces a user-testable artifact or the user requests it.

Load `references/rc-version.md` and follow it. It chooses only a release candidate; the final `MAJOR.MINOR.PATCH` belongs to the release skill and is never chosen, assigned, or recorded here. The chosen RC is the only version passed to step 9.

### 9. Prepare a testable executable

Use the RC version chosen in step 8. Delegate to a `rust-dev` subagent:

```text
Prepare a testable executable for <scope> at <baseline commit> with version <X.Y.Z-rc.N>.

Read the scope and its tasks from Papyrus.
Do not edit source, tests, configuration, or managed records.
Build the runnable artifact with the project's Cargo workspace.
Inject version <X.Y.Z-rc.N> without editing tracked files; the executable must report it.
Return:
- executable path;
- exact run command;
- required environment or configuration;
- sample input or seed data;
- every runnable binary and which one represents the scope;
- the version the executable reports;
- any limitation or build failure.
```

- The subagent builds only; it must not fix findings or edit source. A build failure is a quality finding, not a reason to change code.
- Confirm the artifact exists and is executable; run a non-interactive smoke command such as `--help` or a documented health command when available; confirm the reported version matches the RC (a mismatch or missing version is a finding).
- Never run a command that mutates persistent data or needs production credentials. Never edit version files.
- Build a manual test checklist from the milestone or release acceptance criteria and test cases:

| Test | Setup | Command or user step | Expected result |
| --- | --- | --- | --- |
|  |  |  |  |

- If no runnable executable exists for a milestone or release, report `blocked` with the reason.

### 10. Collect closing metrics

Delegate metric collection for the whole scope to a fresh `rust-dev` subagent:

```text
Collect the closing metrics for <scope> at <baseline commit>.

Load `.opencode/skills/verify/references/metrics.md` and follow it exactly. Do not load `write-rust`.
Do not edit source, tests, configuration, managed records, or version files.
Do not build or run the executable; measure the existing repository state.
Measure binary sizes for these paths from step 9: <executable paths, or `none` if no executable was produced>; with none, report `not applicable`.
Run only read-only commands. Use only `./.tmp/` for transient output and remove it before finishing.
Return the completed per-component LOC table, the three largest files per component and overall, cyclomatic and cognitive complexity with source, coverage, binary sizes, and every limitation, in the format defined by the reference.
```

Report the returned metrics and limitations in the reference's format. Reject estimates or invented values; do not rerun the metric commands yourself.

### 11. Classify findings

- `blocker` — exposed secret, exploitable vulnerability, missing required license, disallowed license, unjustified `unsafe`, failing build or tests.
- `high` — high-severity advisory, violated mandatory project quality or security rule, missing required attribution, unverified mandatory control.
- `medium` — medium risk with mitigating conditions, new lint warning, policy gap with limited exposure.
- `low` — hardening or documentation improvement.

Every finding records: dimension (quality, licensing, security), severity, location, violated rule or policy source, evidence, required correction, and whether it blocks the scope. Do not fix findings.

### 12. Verdict

Return `pass` only when the scope is complete; every mandatory quality gate passes; project and dependency licenses satisfy project policy; every mandatory security control passes or is explicitly not applicable; a testable executable was produced for a milestone or release and handed off for manual testing; and no `blocker` or `high` finding remains.

Return `corrections required` for any `blocker` or `high` finding, failed mandatory gate, or failed executable build.

Return `blocked` when the scope is incomplete; a required policy, record, or tool cannot be read; the code cannot be attributed to the scope; a needed dimension is `not configured` and the project requires it; or a milestone or release has no runnable executable.

Medium and low findings are reported but do not change a `pass` verdict unless project policy says they do.

### 13. Present findings and obtain the decision

Group every finding by category (quality, licensing, security) and criticality (blocker, high, medium, low). Show all findings, including low, with location, violated rule, evidence, required correction, and whether they block the scope. Give counts per category and overall; state `none` for an empty category.

Ask one focused question: accept the verification, or create correction tasks naming the findings to correct.

- **Accepted** — only when the verdict is `pass`; continue to step 14.
- **Correction tasks** — list the findings to correct. Do not create the tasks, the audit record, or the commit; stop and report what the owner must convert into correction tasks.
- **Not accepted for another reason** — report the reason and stop.

### 14. Record the accepted verification audit and close an accepted milestone

After the user accepts a `pass` verdict, create exactly one audit record with `papyrus audit create` as defined in the Papyrus section:

- title: `Verification audit <SCOPE-ID>`;
- audit type: `verification`;
- reference: the verified task, milestone, or release;
- content: the accepted report — scope, baseline, verdict, findings by category and criticality, executable RC version, metrics, and limitations;
- status: `issued`.

Record the `AUD` ID in the final report.

Close the milestone only when the verify scope itself is a milestone. If `<SCOPE-ID>` is `TASK-...` or `REL-...`, skip this close entirely and do not run `papyrus milestone close`.

When the verified scope is a milestone, close it after the audit is `issued`:

```bash
papyrus milestone close <MS-ID> --json
```

- Confirm the returned status is `closed`; otherwise stop and report the response.
- Close only the verified milestone.
- If the milestone is already `closed`, record that and do not close it again.

### 15. Commit and merge the accepted verification audit and milestone closure

Run this step only after step 14 created the `issued` audit record, closed the accepted milestone when the scope is a milestone, the verdict is `pass`, and the user accepted it.

Skip this step when the `release` skill invoked the verification: the release procedure carries the uncommitted audit and milestone close record onto its release branch and commits them there. Record the commit and merge as `deferred to release` and stop.

From the repository root:

1. Confirm the base branch, the baseline, and the working tree:

```bash
git rev-parse --abbrev-ref HEAD
git rev-parse HEAD
git status --short
```

The verified baseline must be the current `HEAD`. A change that existed before the verification belongs to the user: leave it in the working tree and never stage it. The audit record and, for a milestone scope, the milestone record must be the only paths you stage.

2. Create the audit branch from the verified baseline:

```bash
git switch -c audit/<AUD-ID>
```

If `audit/<AUD-ID>` already exists, stop and report it.

3. Stage and commit only the audit record and, for a milestone scope, the milestone record. Use `git status --short` to obtain the exact paths:

```bash
git add <audit record path>
git add <milestone record path>  # only for a milestone scope
git commit -m "audit <AUD-ID>: verify <SCOPE-ID>"
```

For a milestone scope, use the message `audit <AUD-ID>: verify <SCOPE-ID> and close <MS-ID>`.

4. Merge the audit branch into the base branch:

```bash
git switch <base-branch>
git merge audit/<AUD-ID> -m "Merge audit <AUD-ID>"
```

5. Confirm the result:

```bash
git log -2 --oneline
git status --short
```

The last two commits are the audit commit and its merge commit; the audit commit contains the audit record and, for a milestone scope, the milestone record. The working tree shows only the changes that existed before the verification.

6. Delete the merged audit branch:

```bash
git branch -d audit/<AUD-ID>
```

Do not push. On an existing `audit/<AUD-ID>` branch, a failed commit, or a merge conflict: stop, leave the audit branch in place, and report it. Never amend, rebase, force, or reuse a commit or branch that already exists.

Record the audit commit ID and the merge commit ID in the final report. Steps 14 and 15 are the only permitted writes; never edit code, other statuses, or other records.

## Report

Return:

- **Scope**: ID, title, type, baseline commit, working-tree state.
- **Policy sources**: TECH/NFR/ADR/rule IDs and repository policy files.
- **Scope completeness**: tasks, milestones, and status.
- **Code quality**: command -> pass/fail; TECH-001 gate results.
- **Licensing**: project license, dependency licenses, notices, headers, checker result.
- **Security**: scanners, secrets result, unsafe review, dependency advisories, NFR coverage.
- **Testable executable**: path, chosen `-rc.N`, base final version, RC ordinal, baseline, run command, environment/configuration, sample input, smoke result, build failure, or `not attempted: prior verification failed`.
- **Manual test checklist**: test | setup | command or user step | expected result.
- **Lines of code**: per-component table for `browser`, `cli`, `core` with file count, total, production, test, test %, mean and P95 LOC/file; three largest files per component and overall; commands and any tool used.
- **Cyclomatic complexity** and **cognitive complexity**: highest value and function/location, medium/high/blocker-band functions, and source (`rust-code-analysis-cli` or `review-quality`).
- **Test coverage**: line and branch coverage when available, command, exclusions or limitations.
- **Binary sizes**: path -> bytes and human-readable size, or `not attempted` / `not applicable`.
- **Findings by category**: quality / licensing / security -> blockers, highs, mediums, lows, with location, rule, evidence, required correction.
- **Severity counts**: per category and overall: blocker / high / medium / low.
- **Decision**: accepted, or correction tasks requested with the findings named.
- **Audit record**: `AUD` ID and status `issued`, or `not created`.
- **Milestone closure**: `MS` ID and status `closed`, `already closed`, or `not applicable` for a task or release scope.
- **Audit commit**: audit commit ID and merge commit ID on the base branch, or `deferred to release`.
- **Limitations**: unavailable tools, unreadable records, unverified controls.
- **Verdict**: `pass`, `corrections required`, or `blocked`.
- **Next action**: who must resolve which finding, or `none`.

## Stop conditions

Stop and report when:

- the scope is missing, ambiguous, or resolves to more than one record;
- the scope is not fully implemented;
- a required Papyrus record or repository policy cannot be read;
- the project has no licensing policy and dependency licensing cannot be judged;
- a required security control cannot be verified;
- the code cannot be attributed to the scope;
- the executable RC baseline, increment class, or RC ordinal cannot be determined;
- a build or test command cannot run;
- after all prior reviews pass, `rust-dev` cannot be started or returns no runnable artifact;
- after all prior reviews pass, a milestone or release has no runnable executable for manual testing;
- the user does not accept the verification or requests correction tasks;
- the accepted verification audit record cannot be created, or the accepted milestone cannot be closed;
- the audit branch already exists, or the audit commit or merge fails or conflicts;
- verification would require editing code, configuration, managed records, or statuses other than the accepted milestone closure.

## Rules

- Read-only except the accepted audit record, the accepted milestone closure, and their commit and merge: never edit code, tests, manifests, lockfiles, CI, requirements, specifications, test cases, tasks, milestones, releases, or managed files.
- Close only the verified milestone, only after the user accepts a `pass` verdict and the audit is `issued`; never close another milestone or a milestone for a task or release scope.
- Never stage, commit, or merge anything other than the audit record and the milestone record; leave pre-existing working-tree changes untouched.
- Never push, amend, rebase, force, or reuse an existing commit or branch.
- Never create correction tasks; report the findings so the owning agent can create them.
- Never reveal secrets or exploit-ready payloads; redact values and report locations.
- Never accept an implementer's summary as evidence. Rerun the build, tests, formatter, linter, license checker, and security scanner.
- Report only findings traceable to evidence; mark unavailable or unverified checks explicitly.
- Use only `./.tmp/` for transient scanner output and remove it before finishing.
