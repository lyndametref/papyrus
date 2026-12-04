#!/usr/bin/env bash
# Report workspace line and branch coverage from cargo-llvm-cov.
#
# Run from the repository root:
#
#     bash .opencode/scripts/coverage.sh --json
#
# Requires cargo-llvm-cov and jq. Exit codes: 0 success, 2 usage or read error.
set -euo pipefail

json=0

usage() {
    sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --json)
            json=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "unknown option: $1" >&2
            exit 2
            ;;
    esac
done

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required" >&2
    exit 2
fi
if ! cargo llvm-cov --version >/dev/null 2>&1; then
    if [ "$json" -eq 1 ]; then
        printf '{"available": false, "tool": "cargo-llvm-cov", "reason": "cargo-llvm-cov not installed"}\n'
    else
        echo "Coverage"
        echo "available: no (cargo-llvm-cov not installed)"
    fi
    exit 2
fi
if ! command -v jq >/dev/null 2>&1; then
    echo "error: jq is required" >&2
    exit 2
fi
if [ ! -f apps/Cargo.toml ]; then
    echo "error: missing apps/Cargo.toml" >&2
    exit 2
fi

mkdir -p -- ./.tmp 2>/dev/null || {
    echo "error: cannot create ./.tmp" >&2
    exit 2
}
tmp=$(mktemp ./.tmp/coverage.XXXXXX) || {
    echo "error: cannot create temporary file under ./.tmp" >&2
    exit 2
}
err="$tmp.err"
cleanup() {
    rm -f -- "$tmp" "$err"
}
trap cleanup EXIT

if ! cargo llvm-cov --manifest-path apps/Cargo.toml --workspace --json --summary-only >"$tmp" 2>"$err"; then
    reason=$(tr '\n' ' ' <"$err")
    if [ "$json" -eq 1 ]; then
        printf '{"available": false, "tool": "cargo-llvm-cov", "reason": %s}\n' \
            "$(printf '%s' "$reason" | jq -Rs .)"
    else
        echo "Coverage"
        echo "available: no ($reason)"
    fi
    exit 2
fi

result=$(jq '
    {
        available: true,
        tool: "cargo-llvm-cov",
        lines: {
            percent: (.data[0].totals.lines.percent // null),
            covered: (.data[0].totals.lines.covered // null),
            count: (.data[0].totals.lines.count // null)
        },
        branches: {
            percent: (.data[0].totals.branches.percent // null),
            covered: (.data[0].totals.branches.covered // null),
            count: (.data[0].totals.branches.count // null)
        }
    }
' "$tmp")

if [ "$json" -eq 1 ]; then
    printf '%s\n' "$result"
else
    echo "Coverage"
    jq -r '
        "lines: \(.lines.percent // "not available")% (\(.lines.covered // 0)/\(.lines.count // 0))",
        "branches: \(.branches.percent // "not available")% (\(.branches.covered // 0)/\(.branches.count // 0))"
    ' <<<"$result"
fi
