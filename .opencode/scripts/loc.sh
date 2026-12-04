#!/usr/bin/env bash
# Report per-component Rust line counts, production/test split, and per-file stats.
#
# Run from the repository root:
#
#     bash .opencode/scripts/loc.sh --root apps --json
#
# Defaults to the browser, cli, and core components of this repository.
# Exit codes: 0 success, 2 usage or read error.
set -euo pipefail

root="apps"
json=0
top=3
components=("browser=apps/browser" "cli=apps/cli" "core=apps/libs/core")
components_set=0

usage() {
    sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --root)
            root=$2
            shift 2
            ;;
        --component)
            if [ "$components_set" -eq 0 ]; then
                components=()
                components_set=1
            fi
            components+=("$2")
            shift 2
            ;;
        --top)
            top=$2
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

repo_root=$(git rev-parse --show-toplevel 2>/dev/null || true)
if [ -n "$repo_root" ]; then
    cd "$repo_root"
fi

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    use_git=1
else
    use_git=0
fi

collect_files() {
    local path=$1
    if [ "$use_git" -eq 1 ]; then
        git ls-files -- "$path" 2>/dev/null | awk '/\.rs$/'
    else
        find "$path" -name '*.rs' -not -path '*/target/*' 2>/dev/null | sort
    fi
}

json_escape() {
    printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g'
}

declare -a C_NAME=() C_ROOT=() C_FILES=() C_TOTAL=() C_PROD=() C_TEST=()
declare -a C_TESTP=() C_MEAN=() C_P95=() C_LARGEST=()

add_component() {
    local name=$1 path=$2
    local files=() file total
    local total_lines=0 integration=0 inline=0 test_lines=0 production=0
    local file_count=0 counts="" per_file=""
    local start inline_file

    while IFS= read -r file; do
        [ -n "$file" ] && files+=("$file")
    done < <(collect_files "$path")

    for file in "${files[@]}"; do
        [ -f "$file" ] || continue
        total=$(wc -l <"$file")
        total_lines=$((total_lines + total))
        file_count=$((file_count + 1))
        counts="$counts $total"
        per_file+="$total"$'\t'"$file"$'\n'
        case "$file" in
            */tests/*)
                integration=$((integration + total))
                ;;
            *)
                start=$(awk '/#\[cfg\(test\)\]/{print NR; exit}' "$file")
                if [ -n "$start" ]; then
                    inline_file=$((total - start + 1))
                    inline=$((inline + inline_file))
                fi
                ;;
        esac
    done

    test_lines=$((integration + inline))
    production=$((total_lines - test_lines))

    local mean p95 testp
    if [ "$file_count" -eq 0 ]; then
        mean="0.0"
        p95=0
        testp="0.0"
    else
        mean=$(awk -v t="$total_lines" -v n="$file_count" 'BEGIN {printf "%.1f", t / n}')
        testp=$(awk -v t="$test_lines" -v n="$total_lines" 'BEGIN {printf "%.1f", n ? t * 100.0 / n : 0}')
        p95=$(printf '%s\n' $counts | sort -n | awk -v n="$file_count" '{a[NR]=$1} END {print a[int((95*n+99)/100)]}')
    fi

    local largest
    largest=$(printf '%s' "$per_file" | sort -t $'\t' -k1,1nr -k2,2 | head -n "$top")

    C_NAME+=("$name")
    C_ROOT+=("$path")
    C_FILES+=("$file_count")
    C_TOTAL+=("$total_lines")
    C_PROD+=("$production")
    C_TEST+=("$test_lines")
    C_TESTP+=("$testp")
    C_MEAN+=("$mean")
    C_P95+=("$p95")
    C_LARGEST+=("$largest")
}

for spec in "${components[@]}"; do
    case "$spec" in
        *=*) add_component "${spec%%=*}" "${spec#*=}" ;;
        *) echo "error: --component must be NAME=PATH: $spec" >&2; exit 2 ;;
    esac
done

add_component "all" "$root"
all_index=$((${#C_NAME[@]} - 1))

if [ "$json" -eq 1 ]; then
    printf '{\n'
    printf '  "root": "%s",\n' "$(json_escape "$root")"
    printf '  "components": [\n'
    for i in "${!C_NAME[@]}"; do
        [ "$i" -gt 0 ] && printf ',\n'
        printf '    {\n'
        printf '      "name": "%s",\n' "$(json_escape "${C_NAME[$i]}")"
        printf '      "root": "%s",\n' "$(json_escape "${C_ROOT[$i]}")"
        printf '      "files": %d,\n' "${C_FILES[$i]}"
        printf '      "total": %d,\n' "${C_TOTAL[$i]}"
        printf '      "production": %d,\n' "${C_PROD[$i]}"
        printf '      "test": %d,\n' "${C_TEST[$i]}"
        printf '      "test_percent": %s,\n' "${C_TESTP[$i]}"
        printf '      "mean_loc": %s,\n' "${C_MEAN[$i]}"
        printf '      "p95_loc": %d,\n' "${C_P95[$i]}"
        printf '      "largest": ['
        first=1
        while IFS=$'\t' read -r lines path; do
            [ -n "${path:-}" ] || continue
            if [ "$first" -eq 1 ]; then first=0; else printf ','; fi
            printf '{"path": "%s", "lines": %d}' "$(json_escape "$path")" "$lines"
        done <<<"${C_LARGEST[$i]}"
        printf ']\n    }'
    done
    printf '\n  ],\n'
    printf '  "overall": {\n'
    printf '    "files": %d,\n' "${C_FILES[$all_index]}"
    printf '    "total": %d,\n' "${C_TOTAL[$all_index]}"
    printf '    "production": %d,\n' "${C_PROD[$all_index]}"
    printf '    "test": %d,\n' "${C_TEST[$all_index]}"
    printf '    "test_percent": %s,\n' "${C_TESTP[$all_index]}"
    printf '    "mean_loc": %s,\n' "${C_MEAN[$all_index]}"
    printf '    "p95_loc": %d\n' "${C_P95[$all_index]}"
    printf '  }\n'
    printf '}\n'
else
    echo "Lines of code"
    for i in "${!C_NAME[@]}"; do
        echo "${C_NAME[$i]} (${C_ROOT[$i]})"
        echo "  files: ${C_FILES[$i]}"
        echo "  total: ${C_TOTAL[$i]}"
        echo "  production: ${C_PROD[$i]}"
        echo "  test: ${C_TEST[$i]} (${C_TESTP[$i]}%)"
        echo "  mean loc/file: ${C_MEAN[$i]}"
        echo "  p95 loc/file: ${C_P95[$i]}"
        echo "  largest:"
        while IFS=$'\t' read -r lines path; do
            [ -n "${path:-}" ] || continue
            echo "    $lines $path"
        done <<<"${C_LARGEST[$i]}"
    done
fi
