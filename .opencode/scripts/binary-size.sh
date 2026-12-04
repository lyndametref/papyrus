#!/usr/bin/env bash
# Report byte and human-readable sizes for built executables.
#
# Run from the repository root:
#
#     bash .opencode/scripts/binary-size.sh --path apps/target/release/papyrus --json
#
# Missing paths are reported as errors; the script still lists every requested path.
# Exit codes: 0 success, 2 usage or read error.
set -euo pipefail

paths=()
json=0

usage() {
    sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --path)
            paths+=("$2")
            shift 2
            ;;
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

if [ "${#paths[@]}" -eq 0 ]; then
    echo "error: at least one --path is required" >&2
    exit 2
fi

for tool in stat numfmt; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "error: missing required tool: $tool" >&2
        exit 2
    }
done

json_escape() {
    printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g'
}

entries=()
status=0
for path in "${paths[@]}"; do
    if [ -f "$path" ]; then
        bytes=$(stat -c '%s' "$path")
        human=$(numfmt --to=iec-i --suffix=B "$bytes")
        entries+=("$path"$'\t'"$bytes"$'\t'"$human"$'\t'"ok")
    else
        entries+=("$path"$'\t'"0"$'\t'"-"$'\t'"missing")
        status=2
    fi
done

if [ "$json" -eq 1 ]; then
    printf '{\n  "binaries": ['
    first=1
    for entry in "${entries[@]}"; do
        IFS=$'\t' read -r path bytes human state <<<"$entry"
        if [ "$first" -eq 1 ]; then first=0; else printf ','; fi
        if [ "$state" = "ok" ]; then
            printf '\n    {"path": "%s", "bytes": %s, "human": "%s", "exists": true}' \
                "$(json_escape "$path")" "$bytes" "$(json_escape "$human")"
        else
            printf '\n    {"path": "%s", "bytes": null, "human": null, "exists": false, "error": "not found"}' \
                "$(json_escape "$path")"
        fi
    done
    printf '\n  ]\n}\n'
else
    echo "Binary sizes"
    for entry in "${entries[@]}"; do
        IFS=$'\t' read -r path bytes human state <<<"$entry"
        if [ "$state" = "ok" ]; then
            echo "$path: $bytes bytes ($human)"
        else
            echo "$path: not found"
        fi
    done
fi

exit "$status"
