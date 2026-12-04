# Choosing the executable RC version

Load this reference at step 8 of `verify`, after that step's preconditions are met. Verification chooses only a release candidate. The final `MAJOR.MINOR.PATCH` is chosen by the release skill; never choose, assign, or record a final version here.

First load `.opencode/references/versioning.md` and apply it to every `Done` change in scope to get the candidate final version. Do not record it as the release version.

Then choose the next RC ordinal `N`:

- find existing `<MAJOR.MINOR.PATCH>-rc.<N>` and `v<MAJOR.MINOR.PATCH>-rc.<N>` tags, release records, and `builds/<version>/` directories;
- use the highest existing `N` plus one, or `1` when none exists;
- never reuse an existing RC version.

Record the baseline, classification evidence per task, increment class, candidate final version, RC ordinal, and the chosen `<MAJOR.MINOR.PATCH>-rc.<N>` string.

The chosen RC version is the only version passed to step 9. It must be injected without editing tracked files (environment variable, CLI flag, or generated manifest). If the executable cannot report a version without editing tracked files, record the limitation; never edit version files during verification.
