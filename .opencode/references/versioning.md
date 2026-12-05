# Shared versioning rules

Canonical SemVer rules used by both `verify` (to derive a release candidate) and `release` (to choose the final version). Load this file from either skill; do not duplicate the algorithm in a skill body.

## 1. Establish the baseline

In this order:

- the highest final SemVer Git tag, ignoring prerelease and `-rc.N` tags: `git tag --list 'v*' --sort=-v:refname` plus variants without the `v` prefix;
- the highest final version recorded on a released Papyrus release record — read it with `papyrus release list --json` and `papyrus release view <REL-ID> --json` (run `papyrus --help` for anything missing);
- otherwise ask one focused question and stop. Never guess.

Cross-check `apps/Cargo.toml`; if it disagrees, report the discrepancy and ask which is authoritative.

## 2. Classify every `Done` change in scope

- `breaking` — public API, file format, or CLI argument renamed, removed, or changed semantics: **major**;
- `feature` — backward-compatible addition: **minor**;
- `chore` — documentation, dependency update, refactor with no behavior change, tests, build changes: **patch**.

Any breaking change wins; otherwise any feature; otherwise patch.

## 3. Pre-1.0.0

A breaking change on a pre-1.0.0 baseline: ask whether to use `1.0.0` or `0.(MINOR+1).0`.

## 4. Compute the final version

Compute `MAJOR.MINOR.PATCH` from the baseline and increment class.

## 5. Collision check

Stop if `MAJOR.MINOR.PATCH` already exists as a final Git tag, a released Papyrus release record, or a build under `builds/<version>/`. Never overwrite a version.

## 6. Record evidence

Record the baseline, classification evidence per `Done` change, increment class, and computed `MAJOR.MINOR.PATCH`. `verify` then derives an RC ordinal in its own reference; `release` uses the computed version directly.
