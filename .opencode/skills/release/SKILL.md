---
name: release
description: Verify a whole release, choose its final version, record the code audit and release report, build deterministic Debian packages, and merge the release into main with a tag.
---

# Release

Procedure for the `quality-gatekeeper` agent.

A release is verified as a whole, versioned without an RC suffix, audited, packaged, reported, committed, merged into `main`, and tagged. The release is not pushed or deployed.

## Inputs

- The release ID passed to `/release`, or a search phrase that resolves to exactly one release.
- The release, its milestones, tasks, audits, and reports.
- `TECH-024`, `TECH-026`, `TECH-027`, and `TECH-028` for packaging.
- The current Git baseline and the packaging tree under `apps/scripts/` and `packaging/deb/`.

## Papyrus

Use the `papyrus` CLI for every read and write. Never edit Papyrus-managed files directly. Run all commands from the repository root and add `--json` when parsing IDs, metadata, references, or report state.

Read the release scope:

```bash
papyrus release list --json
papyrus release view <REL-ID> --json
papyrus milestone list --json
papyrus task list --milestone <MS-ID> --json
papyrus task view <TASK-ID> --json
papyrus audit list --json
papyrus audit view <AUD-ID> --json
papyrus release-reports list --json
papyrus release-reports view <RELR-ID> --json
```

Read every milestone whose `metadata.release` equals the release ID, then every task in each milestone. Use the highest final SemVer version on a record with the `released` label; ignore prerelease and `-rc.N` versions.

Write the release record:

```bash
papyrus release edit <REL-ID> \
  --title "Release <version>" \
  --description "Released <version> from <baseline>; verification audit <AUD-ID>; tag v<version>." \
  --reference <AUD-ID> \
  --json
papyrus release close <REL-ID> --json
```

Write the release report:

```bash
papyrus release-reports create "Release report <REL-ID> <version>" \
  --description - \
  --reference <REL-ID> \
  --reference <AUD-ID> \
  --label release \
  --json <<'EOF'
<release report body>
EOF
papyrus release-reports edit <RELR-ID> \
  --description - \
  --reference <REL-ID> \
  --reference <AUD-ID> \
  --json <<'EOF'
<complete release report body>
EOF
papyrus release-reports status <RELR-ID> issued --json
```

- Close the release only after verification, packaging, and final checks pass, immediately before the release commit.
- `--reference` adds values; read the record back and do not repeat an existing reference.
- Use statuses from `papyrus.config.yml`.
- Never edit tasks, milestones, requirements, specifications, test cases, decisions, or other managed records.

If a command or option is missing, run `papyrus --help` or `papyrus <command> --help`.

Stop and report the exact command and error on an unexpected result, a missing release, milestone, task, audit, or report, an incomplete release, or a write outside the release record, release report, and verification audit.

## Preconditions

- The release exists and is not already released.
- Every milestone assigned to the release has only `Done` tasks.
- The working tree is clean before verification starts.
- The current branch is `main`; `release/<version>` does not exist.
- No final tag or released record already uses the chosen version.

Stop and report when a precondition fails. Do not repair the release scope during release.

## Procedure

### 1. Resolve the release

Load `verify`.

Read the release and its milestone assignments. If the scope is missing, ambiguous, or resolves to more than one release, ask one focused question and stop.

Confirm:

- the release is not already released;
- every milestone has only `Done` tasks;
- the release has at least one milestone;
- the working tree is clean;
- the current branch is `main`.

Record the base commit with `git rev-parse HEAD`.

### 2. Verify the whole release

Run the `verify` skill for the release ID. Use the whole release scope, not only the last task or milestone.

Require:

- every verification dimension passes;
- the verdict is `pass`;
- no `blocker` or `high` finding remains;
- the user accepts the verification result;
- the verification audit is created.

Run the verification as a nested run: `verify` step 15 does not run, so the audit record stays uncommitted for the release branch. Do not commit it here.

If the verdict is `corrections required` or `blocked`, stop. Report the findings and leave correction tasks to the owning agent.

Record the verification `AUD` ID. This is the code audit linked from the release report.

### 3. Choose the final release version

Load `.opencode/references/versioning.md` and apply it to every `Done` change in the release. Use the computed `MAJOR.MINOR.PATCH` directly as the final version. Never choose an RC or prerelease version; stop on any collision the shared rules require.

Record the version and the audit link on the release record with `papyrus release edit`.

### 4. Create the release branch

Create one release branch from `main`:

```text
release/<version>
```

If the branch already exists, stop and report it. Do not reuse an old release branch.

The verification audit written during step 2 must remain in the working tree and be carried onto this branch.

### 5. Create the release report

Create a `release-reports` record with `papyrus release-reports create` before packaging. It must include:

- release ID and final version;
- release scope: milestones, tasks, and implemented requirements;
- code audit link and `AUD` ID;
- verification verdict and findings by category and criticality;
- placeholder package evidence;
- planned tag `v<version>`;
- limitations and open questions.

Keep the report `draft` until packaging and final checks pass.

### 6. Build the Debian packages

Packaging is delegated to a fresh `rust-dev` subagent. Spawn one fresh subagent per packaging responsibility; do not reuse a subagent from implementation or verification.

Before delegating, confirm the deterministic script exists at:

```text
apps/scripts/build-deb.sh
```

If it is missing or does not implement the packaging contract below, spawn a fresh `rust-dev` to create or repair it. The packaging work must not change product behavior; it may add only packaging tooling and the required packaging tree.

Then spawn a fresh `rust-dev` to build the packages:

```text
Build the Debian packages for release <REL-ID> version <version>.

Work from the repository root on branch release/<version>.
Read TECH-024, TECH-026, TECH-027, and TECH-028.
Run apps/scripts/build-deb.sh --version <version> --out builds/<version>.
Do not edit source, tests, configuration, or managed records.
Do not push, merge, tag, or commit.
Return:
- script path and exact command;
- every produced .deb path;
- byte size and SHA-256 of each .deb;
- dpkg-deb control fields and package dependency values;
- packaged payload list;
- any missing prerequisite or build failure.
```

If a packaging prerequisite is missing, stop. Do not invent man pages, copyright notices, vendor assets, or package metadata to make packaging pass.

### 7. Verify the packages

After `rust-dev` returns, independently check:

- exactly three files exist:
  - `papyrus-core_<version>_amd64.deb`
  - `papyrus_<version>_amd64.deb`
  - `papyrus-browser_<version>_amd64.deb`
- each file is non-empty and under `builds/<version>/`;
- each `Version:` is exactly `<version>`;
- each `Architecture:` is `amd64`;
- `papyrus` and `papyrus-browser` declare `Depends: papyrus-core (= <version>)`;
- `papyrus-core` declares no dependency on another Papyrus package;
- the payload matches TECH-026 and TECH-024:
  - `/usr/bin/papyrus` in `papyrus`;
  - `/usr/bin/papyrus-browser` in `papyrus-browser`;
  - manual pages in their owning packages;
  - a copyright file in every package;
- `SHA256SUMS` matches the produced files;
- `dpkg-deb --info` and `dpkg-deb --contents` succeed for every package.

Record the package evidence. A failed check is a release blocker; do not merge or tag.

### 8. Re-run the release checks

Run from `apps/`:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace
cargo build --workspace
bash -n scripts/build-deb.sh
```

Use the project's actual commands when TECH-001 or CI defines different ones. A command that cannot run is a failed gate, never a pass.

Confirm:

- the package script is executable;
- build output and `builds/` are not staged;
- the working tree contains only intended release changes.

### 9. Finalize the report and release record

Update the release report with `papyrus release-reports edit`:

- package paths, sizes, and SHA-256 values;
- audit link;
- verification verdict and findings;
- planned tag `v<version>`;
- release commit and merge intent;
- limitations, or `none`.

Set the report status `issued`.

Update and close the release record:

- title `Release <version>`;
- description with the version, `AUD` ID, and tag `v<version>`;
- reference the `AUD` ID;
- close the release.

### 10. Commit the release branch

On `release/<version>`:

```bash
git status --short
git add -A
git commit -m "Release <version>"
```

Confirm the commit includes the audit, release report, release record, and packaging tooling, and excludes `builds/` and other ignored artifacts.

### 11. Merge into main and tag

```bash
git switch main
git merge release/<version> -m "Release <version>"
git tag -a v<version> -m "Release <version>"
```

Confirm:

- `git rev-parse HEAD` equals `git rev-parse v<version>`;
- `git status --short` is clean;
- the tag is not pushed.

After the merge succeeds, delete the merged release branch:

```bash
git branch -d release/<version>
```

Confirm `git branch --list release/<version>` is empty.

Do not push. Do not create a tag that already exists.

### 12. Report the release

Return:

- release ID and final version;
- baseline and increment;
- verification verdict;
- `AUD` ID and link;
- `RELR` ID and status;
- release branch and merge commit;
- tag `v<version>`;
- package paths, sizes, and SHA-256 values;
- commands run and their outcome;
- limitations or `none`;
- next action, normally `none`.

## Packaging contract

`apps/scripts/build-deb.sh` must:

- accept `--version <X.Y.Z>` and `--out <dir>`;
- reject prerelease and RC versions;
- refuse an existing output directory;
- build the three release binaries with Cargo `--release --locked`;
- generate and validate the man pages required by TECH-024;
- stage the payloads defined by TECH-026;
- write `Version: <version>` and `Architecture: amd64` in every control file;
- write `Depends: papyrus-core (= <version>)` in the two front-end packages;
- use `SOURCE_DATE_EPOCH`, normalised ownership, and `gzip -9n`;
- create `papyrus-core_<version>_amd64.deb`, `papyrus_<version>_amd64.deb`, and `papyrus-browser_<version>_amd64.deb`;
- write `SHA256SUMS`;
- print one produced `.deb` path per line and diagnostics to stderr;
- fail on missing man pages, copyright files, vendor manifest, control tree, or package metadata;
- require no network access.

## Failure handling

| Outcome | Action |
| --- | --- |
| Release scope incomplete | Stop; return to implementation. |
| Verification not `pass` | Stop; report findings; do not create the release. |
| Version baseline ambiguous | Ask and stop. |
| Version already exists | Stop; never overwrite a version. |
| Packaging script missing or broken | Fresh `rust-dev` creates or repairs it; do not change product behavior. |
| Packaging prerequisite missing | Stop; report the missing record or file. |
| Package verification fails | Stop; do not merge or tag. |
| Final checks fail | Stop; do not merge or tag. |
| Merge conflict | Stop; leave the release branch in place; do not create the tag. |
| Tag exists | Stop; never move or overwrite the tag. |
| Report or audit creation fails | Stop; do not merge or tag. |

## Rules

- One release per invocation.
- Verification is `pass` before any version, report, package, merge, or tag action.
- The final version has no RC suffix.
- The code audit is the verification audit referenced by the release report.
- Packaging is deterministic and reproducible from the release commit.
- The release script does not edit product code; packaging repairs are limited to packaging tooling.
- The release commit contains the audit, report, release record, and packaging tooling.
- Merge into `main`; tag `v<version>` on the merge commit.
- Delete the merged branch after a successful merge.
- Never push, deploy, or publish.
- Never overwrite an existing tag, version, package directory, audit, or release report.
- Use only `./.tmp/` for transient output and remove it before finishing.
