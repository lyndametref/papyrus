#!/usr/bin/env bash
# Report Rust cyclomatic, cognitive, and function-length metrics.
#
# Run from the repository root:
#
#     bash .opencode/scripts/complexity.sh --root apps --json
#
# This script calculates metrics only. It applies no thresholds and makes no verdict.
# Uses rust-code-analysis-cli.
# Exit codes: 0 success, 2 usage or read error.
set -euo pipefail

root="apps"
json=0
top=10

usage() {
    sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --root)
            root=$2
            shift 2
            ;;
        --json)
            json=1
            shift
            ;;
        --top)
            top=$2
            shift 2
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

case "$top" in
    ''|*[!0-9]*)
        echo "error: --top must be an integer" >&2
        exit 2
        ;;
esac
if [ "$top" -lt 1 ]; then
    echo "error: --top must be at least 1" >&2
    exit 2
fi

if [ ! -d "$root" ]; then
    echo "error: --root is not a directory: $root" >&2
    exit 2
fi

if ! command -v rust-code-analysis-cli >/dev/null 2>&1; then
    if [ "$json" -eq 1 ]; then
        printf '{"available": false, "tool": "rust-code-analysis-cli", "root": "%s", "reason": "rust-code-analysis-cli not found"}\n' "$root"
    else
        echo "Complexity"
        echo "available: no (rust-code-analysis-cli not found)"
    fi
    exit 2
fi

if ! command -v jq >/dev/null 2>&1; then
    echo "error: jq is required" >&2
    exit 2
fi

tmpdir="${TMPDIR:-./.tmp}"
mkdir -p -- "$tmpdir" 2>/dev/null || {
    echo "error: cannot create temporary directory under ./.tmp" >&2
    exit 2
}
tmp=$(mktemp "$tmpdir/complexity.XXXXXX") || {
    echo "error: cannot create temporary file under ./.tmp" >&2
    exit 2
}
cleanup() {
    rm -f -- "$tmp" "$tmp.err"
}
trap cleanup EXIT

if ! rust-code-analysis-cli -m -p "$root" -O json --pr >"$tmp" 2>"$tmp.err"; then
    reason=$(tr '\n' ' ' <"$tmp.err")
    if [ "$json" -eq 1 ]; then
        printf '{"available": false, "tool": "rust-code-analysis-cli", "root": %s, "reason": %s}\n' \
            "$(printf '%s' "$root" | jq -Rs .)" "$(printf '%s' "$reason" | jq -Rs .)"
    else
        echo "Complexity"
        echo "available: no ($reason)"
    fi
    exit 2
fi

functions=$(jq -s '
    def functions($file):
        if type == "object" then
            (if .kind? == "function" then
                {
                    file: $file,
                    name: (.name // "<anonymous>"),
                    start_line: (.start_line // 0),
                    end_line: (.end_line // 0),
                    cyclomatic: (.metrics.cyclomatic.sum // 0),
                    cognitive: (.metrics.cognitive.sum // 0),
                    length: ((.end_line // 0) - (.start_line // 0) + 1)
                }
            else empty end),
            ((.spaces // [])[] | functions($file))
        else empty end;
    [ .[] | . as $root | functions($root.name) ]
' "$tmp")

result=$(jq -n \
    --arg root "$root" \
    --argjson functions "$functions" '
    {
        available: true,
        tool: "rust-code-analysis-cli",
        root: $root,
        function_count: ($functions | length),
        functions: $functions,
        highest_cyclomatic: ($functions | max_by(.cyclomatic)?),
        highest_cognitive: ($functions | max_by(.cognitive)?),
        highest_length: ($functions | max_by(.length)?)
    }
')

if [ "$json" -eq 1 ]; then
    printf '%s\n' "$result"
else
    echo "Complexity"
    echo "root: $root"
    echo "functions: $(jq '.function_count' <<<"$result")"
    jq -r '
        "highest cyclomatic: \(.highest_cyclomatic.cyclomatic // 0) \(.highest_cyclomatic.name // "none") \(.highest_cyclomatic.file // ""):\(.highest_cyclomatic.start_line // 0)",
        "highest cognitive: \(.highest_cognitive.cognitive // 0) \(.highest_cognitive.name // "none") \(.highest_cognitive.file // ""):\(.highest_cognitive.start_line // 0)",
        "highest length: \(.highest_length.length // 0) \(.highest_length.name // "none") \(.highest_length.file // ""):\(.highest_length.start_line // 0)"
    ' <<<"$result"
    echo "top functions by cyclomatic:"
    jq -r '
        .functions
        | sort_by(-.cyclomatic, -.cognitive, -.length)
        | .[0:'"$top"'][]
        | "  cyclomatic=\(.cyclomatic) cognitive=\(.cognitive) length=\(.length) \(.file):\(.start_line) \(.name)"
    ' <<<"$result"
fi
