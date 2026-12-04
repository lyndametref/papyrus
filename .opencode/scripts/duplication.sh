#!/usr/bin/env bash
# Report duplicated Rust line blocks for the change under review.
#
# A block is a maximal run of at least --min-lines normalized lines that occurs
# more than once. Normalization ignores blank lines, comments, attributes,
# imports, and punctuation-only lines, so the result reflects logic and
# fixtures rather than braces.
#
# Run from the repository root:
#
#     bash .opencode/scripts/duplication.sh --root apps --git-changed --json
#
# Exit codes: 0 pass, 1 gate failure, 2 usage or read error.
set -euo pipefail

root="."
min_lines=6
max_percent=5.0
max_block=10
show_blocks=20
json=0
git_changed=0
files=()

usage() {
    sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --root)
            root=$2
            shift 2
            ;;
        --git-changed)
            git_changed=1
            shift
            ;;
        --min-lines)
            min_lines=$2
            shift 2
            ;;
        --max-percent)
            max_percent=$2
            shift 2
            ;;
        --max-block)
            max_block=$2
            shift 2
            ;;
        --show-blocks)
            show_blocks=$2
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
        --)
            shift
            files+=("$@")
            break
            ;;
        -*)
            echo "unknown option: $1" >&2
            exit 2
            ;;
        *)
            files+=("$1")
            shift
            ;;
    esac
done

case "$min_lines" in
    ''|*[!0-9]*)
        echo "error: --min-lines must be an integer" >&2
        exit 2
        ;;
esac

if [ "$min_lines" -lt 2 ]; then
    echo "error: --min-lines must be at least 2" >&2
    exit 2
fi

repo_root=$(git rev-parse --show-toplevel 2>/dev/null || true)
if [ -z "$repo_root" ]; then
    if [ "$git_changed" -eq 1 ]; then
        echo "error: --git-changed requires a git repository" >&2
        exit 2
    fi
    repo_root=$(pwd)
fi
cd "$repo_root"

if [ ! -d "$root" ]; then
    echo "error: --root is not a directory: $root" >&2
    exit 2
fi

in_root() {
    if [ "$root" = "." ]; then
        return 0
    fi
    case "$1" in
        "$root"/*) return 0 ;;
        *) return 1 ;;
    esac
}

declare -A seen=()
all_files=()
selected=()

add_all() {
    local path=$1
    case "$path" in
        *.rs) ;;
        *) return 0 ;;
    esac
    in_root "$path" || return 0
    [ -f "$path" ] || return 0
    [ -n "${seen[$path]:-}" ] && return 0
    seen[$path]=1
    all_files+=("$path")
}

if [ "${#files[@]}" -eq 0 ] && [ "$git_changed" -eq 1 ]; then
    while IFS= read -r line; do
        [ -n "$line" ] || continue
        path=${line:3}
        case "$path" in
            *" -> "*) path=${path##* -> } ;;
        esac
        case "$path" in
            *.rs) ;;
            *) continue ;;
        esac
        in_root "$path" || continue
        [ -f "$path" ] || continue
        selected+=("$path")
    done < <(git status --porcelain)
else
    for path in "${files[@]}"; do
        case "$path" in
            *.rs) ;;
            *) continue ;;
        esac
        in_root "$path" || continue
        [ -f "$path" ] || continue
        selected+=("$path")
    done
fi

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    while IFS= read -r path; do
        add_all "$path"
    done < <(git ls-files -- '*.rs')
    while IFS= read -r path; do
        add_all "$path"
    done < <(git ls-files --others --exclude-standard -- '*.rs')
else
    while IFS= read -r path; do
        add_all "$path"
    done < <(find "$root" -name '*.rs' -not -path '*/target/*' | sort)
fi

if [ "${#all_files[@]}" -eq 0 ]; then
    if [ "$json" -eq 1 ]; then
        printf '{\n  "scope": "%s",\n  "analyzed_files": 0,\n  "analyzed_lines": 0,\n  "duplicated_lines": 0,\n  "duplication_percent": 0.00,\n  "longest_block_lines": 0,\n  "blocks_reported": 0,\n  "verdict": "pass",\n  "blocks": []\n}\n' \
            "$([ "$git_changed" -eq 1 ] && echo changed || echo all)"
    else
        echo "Duplication metric"
        echo "scope: 0 files, 0 lines"
        echo "duplicated: 0 lines (0.00%)"
        echo "longest block: 0 lines"
        echo "gate: PASS"
    fi
    exit 0
fi

changed_scope=0
if [ "$git_changed" -eq 1 ] || [ "${#files[@]}" -gt 0 ]; then
    changed_scope=1
fi

export DUP_SELECTED
DUP_SELECTED=$(
    if [ "${#selected[@]}" -gt 0 ]; then
        printf '%s\n' "${selected[@]}"
    fi
)
export DUP_CHANGED=$changed_scope

awk \
    -v min_lines="$min_lines" \
    -v max_percent="$max_percent" \
    -v max_block="$max_block" \
    -v show_blocks="$show_blocks" \
    -v json="$json" '
function escape(value) {
    gsub(/\\/, "\\\\", value)
    gsub(/"/, "\\\"", value)
    return value
}

function place(start) {
    return file_of[start] ":" line_of[start] "-" line_of[start + min_lines - 1]
}

BEGIN {
    changed = (ENVIRON["DUP_CHANGED"] == "1")
    if (ENVIRON["DUP_SELECTED"] != "") {
        count = split(ENVIRON["DUP_SELECTED"], selected, "\n")
        for (i = 1; i <= count; i++) {
            if (selected[i] != "") {
                wanted[selected[i]] = 1
            }
        }
    }
    total = 0
    duplicated = 0
    longest = 0
    analyzed_files = 0
    gidx = 0
    file_count = 0
    previous = ""
}

FNR == 1 {
    scanned[FILENAME] = 1
}

{
    line = $0
    sub(/^[ \t]+/, "", line)
    sub(/[ \t]+$/, "", line)
    if (line == "") next
    if (line ~ /^[(){}\[\];,]+$/) next
    if (line ~ /^\/\// || line ~ /^\/\*/ || line ~ /^\*/ || line ~ /^\*\//) next
    if (line ~ /^#\[/) next
    if (line ~ /^(pub[ \t]+)?use[ \t]/) next
    gsub(/[ \t]+/, " ", line)

    gidx++
    text[gidx] = line
    file_of[gidx] = FILENAME
    line_of[gidx] = FNR

    if (FILENAME != previous) {
        file_count++
        file_start[file_count] = gidx
        previous = FILENAME
    }
    file_index_of[gidx] = file_count
    file_length[file_count] = gidx - file_start[file_count] + 1
}

END {
    for (f = 1; f <= file_count; f++) {
        start = file_start[f]
        nlines = file_length[f]
        for (offset = 0; offset + min_lines <= nlines; offset++) {
            gidx = start + offset
            key = text[gidx]
            for (step = 1; step < min_lines; step++) {
                key = key SUBSEP text[gidx + step]
            }
            if (key in occurrences) {
                occurrences[key] = occurrences[key] " " gidx
            } else {
                occurrences[key] = gidx
            }
        }
    }

    candidate_count = 0
    for (key in occurrences) {
        n = split(occurrences[key], pos, " ")
        if (n < 2) continue
        for (a = 1; a < n; a++) {
            for (b = a + 1; b <= n; b++) {
                left = pos[a]
                right = pos[b]
                left_file = file_index_of[left]
                right_file = file_index_of[right]

                back = 0
                while (left - back - 1 >= file_start[left_file] &&
                       right - back - 1 >= file_start[right_file] &&
                       text[left - back - 1] == text[right - back - 1]) {
                    back++
                }

                forward = 0
                while (left + forward < file_start[left_file] + file_length[left_file] &&
                       right + forward < file_start[right_file] + file_length[right_file] &&
                       text[left + forward] == text[right + forward]) {
                    forward++
                }

                left_start = left - back
                right_start = right - back
                block_length = back + forward
                if (right_start <= left_start + block_length - 1) {
                    block_length = right_start - left_start
                }
                if (block_length < min_lines) continue

                signature = left_start SUBSEP right_start SUBSEP block_length
                if (signature in seen_block) continue
                seen_block[signature] = 1
                candidate_count++
                candidate_left[candidate_count] = left_start
                candidate_right[candidate_count] = right_start
                candidate_length[candidate_count] = block_length
            }
        }
    }

    block_count = 0
    for (c = 1; c <= candidate_count; c++) {
        contained = 0
        for (d = 1; d <= candidate_count; d++) {
            if (d == c) continue
            if (candidate_length[d] < candidate_length[c]) continue
            if (candidate_left[d] <= candidate_left[c] &&
                candidate_left[c] + candidate_length[c] - 1 <= candidate_left[d] + candidate_length[d] - 1 &&
                candidate_right[d] <= candidate_right[c] &&
                candidate_right[c] + candidate_length[c] - 1 <= candidate_right[d] + candidate_length[d] - 1) {
                contained = 1
                break
            }
        }
        if (contained) continue
        block_count++
        block_left[block_count] = candidate_left[c]
        block_right[block_count] = candidate_right[c]
        block_size[block_count] = candidate_length[c]
    }

    reported = 0
    reported_limit = 0
    for (b = 1; b <= block_count; b++) {
        left = block_left[b]
        right = block_right[b]
        if (changed && !(file_of[left] in wanted) && !(file_of[right] in wanted)) {
            continue
        }
        reported++
        if (block_size[b] > longest) longest = block_size[b]
        if (reported <= show_blocks) {
            reported_limit++
            shown_size[reported_limit] = block_size[b]
            shown_left[reported_limit] = left
            shown_right[reported_limit] = right
        }
    }

    for (f = 1; f <= file_count; f++) {
        path = file_of[file_start[f]]
        if (changed && !(path in wanted)) continue
        total += file_length[f]
    }
    if (changed) {
        for (path in scanned) {
            if (path in wanted) analyzed_files++
        }
    } else {
        for (path in scanned) analyzed_files++
    }

    for (b = 1; b <= block_count; b++) {
        left = block_left[b]
        right = block_right[b]
        if (changed && !(file_of[left] in wanted) && !(file_of[right] in wanted)) {
            continue
        }
        for (side = 0; side < 2; side++) {
            start = side == 0 ? left : right
            for (offset = 0; offset < block_size[b]; offset++) {
                gidx = start + offset
                if (changed && !(file_of[gidx] in wanted)) continue
                covered[file_of[gidx] SUBSEP line_of[gidx]] = 1
            }
        }
    }
    for (key in covered) duplicated++

    percent = total > 0 ? duplicated * 100.0 / total : 0.0
    passed = (percent <= max_percent && longest <= max_block)
    verdict = passed ? "pass" : "fail"

    if (json) {
        printf "{\n"
        printf "  \"scope\": \"%s\",\n", (changed ? "changed" : "all")
        printf "  \"analyzed_files\": %d,\n", analyzed_files
        printf "  \"analyzed_lines\": %d,\n", total
        printf "  \"duplicated_lines\": %d,\n", duplicated
        printf "  \"duplication_percent\": %.2f,\n", percent
        printf "  \"longest_block_lines\": %d,\n", longest
        printf "  \"blocks_reported\": %d,\n", reported
        printf "  \"thresholds\": {\"min_lines\": %d, \"max_percent\": %.1f, \"max_block\": %d},\n", min_lines, max_percent, max_block
        printf "  \"verdict\": \"%s\",\n", verdict
        printf "  \"blocks\": ["
        for (b = 1; b <= reported_limit; b++) {
            if (b > 1) printf ","
            printf "\n    {\"length\": %d, \"occurrences\": [\"%s\", \"%s\"]}",
                shown_size[b],
                escape(file_of[shown_left[b]] ":" line_of[shown_left[b]] "-" line_of[shown_left[b] + shown_size[b] - 1]),
                escape(file_of[shown_right[b]] ":" line_of[shown_right[b]] "-" line_of[shown_right[b] + shown_size[b] - 1])
        }
        if (reported_limit > 0) printf "\n  "
        printf "]\n}\n"
    } else {
        printf "Duplication metric\n"
        printf "scope: %s (%d files, %d lines)\n", (changed ? "changed" : "all"), analyzed_files, total
        printf "duplicated: %d lines (%.2f%%)\n", duplicated, percent
        printf "longest block: %d lines\n", longest
        printf "gate: %s (percent <= %.1f, block <= %d)\n", toupper(verdict), max_percent, max_block
        for (b = 1; b <= reported_limit; b++) {
            printf "  %d lines: %s:%d-%d, %s:%d-%d\n",
                shown_size[b],
                file_of[shown_left[b]],
                line_of[shown_left[b]],
                line_of[shown_left[b] + shown_size[b] - 1],
                file_of[shown_right[b]],
                line_of[shown_right[b]],
                line_of[shown_right[b] + shown_size[b] - 1]
        }
    }

    exit passed ? 0 : 1
}
' "${all_files[@]}"
