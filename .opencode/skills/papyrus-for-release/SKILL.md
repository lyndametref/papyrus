---
name: papyrus-for-release
description: Papyrus command reference for the quality-gatekeeper release procedure; read a release scope and write its release record, audit link, and release report.
---

# Papyrus for Release

This skill owns the Papyrus command syntax used by the `quality-gatekeeper` agent during release.

`release` owns the release procedure, verification, version choice, packaging, merge, and tag. This skill owns **how to read release records and write the release record and release report**.

Load this skill before any Papyrus command in the release procedure.

## Rules

- Use the `papyrus` CLI for every read and write.
- Never edit Papyrus-managed files directly.
- Read access covers every record type.
- Write access is limited to the release record, the release report, and the verification audit defined by `verify`.
- Never edit tasks, milestones, requirements, specifications, test cases, decisions, or other managed records.
- Use `--json` whenever parsing IDs, metadata, references, or report state.
- Stop and report the exact command and error on an unexpected result.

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
{"id":"RELR-001"}
```

## Read the release scope

```bash
papyrus release list --json
papyrus release view <REL-ID> --json
papyrus milestone list --json
papyrus task list --milestone <MS-ID> --json
papyrus task view <TASK-ID> --json
```

Read every milestone whose `metadata.release` equals the release ID, then every task in each milestone. Confirm every task is `Done` before release.

Read the release's audits and reports:

```bash
papyrus audit list --json
papyrus audit view <AUD-ID> --json
papyrus release-reports list --json
papyrus release-reports view <RELR-ID> --json
```

## Read the final-version baseline

```bash
papyrus release list --json
papyrus release view <REL-ID> --json
```

Use the highest final SemVer version on a record with the `released` label. Ignore prerelease and `-rc.N` versions.

## Write the release record

Set the version and link the audit when the version is chosen:

```bash
papyrus release edit <REL-ID> \
  --title "Release <version>" \
  --description "Released <version> from <baseline>; verification audit <AUD-ID>; tag v<version>." \
  --reference <AUD-ID> \
  --json
```

The description is single-line. Keep detailed evidence in the release report.

Close the release only after verification, packaging, and final checks pass, immediately before the release commit:

```bash
papyrus release close <REL-ID> --json
```

## Create the release report

```bash
papyrus release-reports create "Release report <REL-ID> <version>" \
  --description - \
  --reference <REL-ID> \
  --reference <AUD-ID> \
  --label release \
  --json <<'EOF'
<release report body>
EOF
```

The report references both the release and its verification audit. Include the audit link in the body:

```markdown
## Code audit

- Audit record: [<AUD-ID>](../audits/<AUD-ID>.md)
```

## Update the release report

```bash
papyrus release-reports edit <RELR-ID> \
  --description - \
  --reference <REL-ID> \
  --reference <AUD-ID> \
  --json <<'EOF'
<complete release report body>
EOF
```

`--reference` adds values; read the report back and do not repeat an existing reference.

## Issue the release report

```bash
papyrus release-reports status <RELR-ID> issued --json
```

Use statuses from `document_types.release-reports.statuses` in `papyrus.config.yml`.

## Report fields

| Field | Use |
| --- | --- |
| `status` | Release status; `close` moves it to released |
| `metadata.release` | Release ID that owns a milestone |
| `labels` | `released` marks a completed release |
| `references` | Release scope, verification audit, and required records |
| `description` | Single-line release completion summary |
| `id` | `REL` for the release, `RELR` for the report |

## Stop on Papyrus errors

Stop and report the exact command and error when:

- a release, milestone, task, audit, or report cannot be read;
- the release has no milestones or an incomplete task;
- the release is already released;
- `audit create` or `release-reports create` returns no ID;
- a write would touch anything outside the release record, release report, or verification audit.
