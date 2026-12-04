# Closing metrics

Load this reference at step 10 of `verify`. Collect every metric below. Do not estimate or invent a value.

Run the scripts from the repository root. Each script accepts `--json` and, without it, prints a text report. Exit code `0` means measured and `2` means the metric is unavailable or unreadable. Record exit code `2` as a limitation, never as zero. The scripts calculate metrics only; they do not apply gates or issue verdicts.

## Lines of code

```bash
bash .opencode/scripts/loc.sh --root apps --json
```

The script reports, per component and overall:

- **Files**: tracked `.rs` file count.
- **Total**: physical Rust lines, including tests, comments, and blanks.
- **Integration tests**: lines in files under a component's `tests/` directory.
- **Inline tests**: lines from the first `#[cfg(test)]` to the end of each non-test file.
- **Production**: total minus integration and inline test lines.
- **Test %**: `(integration + inline) / total × 100`, one decimal place.
- **Mean LOC/file**: total divided by file count, one decimal place.
- **P95 LOC/file**: nearest-rank 95th percentile of per-file counts. When fewer than 20 files exist, the largest file is P95.
- **Largest**: the three files with the most physical lines, path and line count, descending.

Report format:

| Component | Files | Total | Production | Test | Test % | Mean LOC/file | P95 LOC/file |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| browser |  |  |  |  |  |  |  |
| cli |  |  |  |  |  |  |  |
| core |  |  |  |  |  |  |  |
| **All components** |  |  |  |  |  |  |  |

Largest three files, per component and overall:

```text
component:
1. <path> — <lines>
2. <path> — <lines>
3. <path> — <lines>
```

If the script is unavailable or fails, report `not measured` with the reason and the fallback commands used, if any.

## Cyclomatic and cognitive complexity

```bash
bash .opencode/scripts/complexity.sh --root apps --json
```

The script uses `rust-code-analysis-cli` and reports every function with its file, line, cyclomatic complexity, cognitive complexity, and function length. It also reports the highest value for each metric. The script applies no thresholds and makes no verdict.

The evaluator applies the TECH-001 complexity gate to the returned values: cyclomatic 10, cognitive 15, function length 40 lines. The medium band is cyclomatic 11-15, cognitive 16-25, or length 41-80. Above-medium functions are cyclomatic >15, cognitive >25, or length >80.

For closing metrics, report the values and state the source. If the script or tool is unavailable, use the values evaluated during `review-quality` and state that source. Do not mix automated and manual values. If neither source produces a numeric value, report `not measured` with the reason.

## Test coverage

```bash
bash .opencode/scripts/coverage.sh --json
```

The script runs `cargo llvm-cov` for the workspace and reports line and branch coverage, with covered and total counts. If `cargo-llvm-cov` is unavailable or the run fails, report `not available` with the reason and any exclusion or limitation.

## Binary size

```bash
bash .opencode/scripts/binary-size.sh --path <executable> [--path <executable>] --json
```

The script reports the exact byte size and a human-readable size for every requested executable. A missing path is reported with `exists: false`.

If no executable was built, report `not attempted` with the reason. If the scope produced no binary, report `not applicable`.
