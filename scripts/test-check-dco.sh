#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Axolotl Team
# SPDX-License-Identifier: GPL-3.0-only

set -euo pipefail

export GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=/dev/null

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
checker="$script_dir/check-dco.sh"
work_root=$(mktemp -d "${TMPDIR:-/tmp}/dco-tests.XXXXXX")
trap 'rm -rf "$work_root"' EXIT

failures=0
last_output=

new_repo() {
    local name=$1
    local repo="$work_root/$name"
    git init -q -b main "$repo"
    git -C "$repo" config user.name "DCO Test"
    git -C "$repo" config user.email "dco-test@example.com"
    git -C "$repo" config commit.gpgsign false
    git -C "$repo" config rerere.enabled false
    git -C "$repo" config core.autocrlf false
    git -C "$repo" config core.eol lf
    printf 'base\n' > "$repo/base.txt"
    git -C "$repo" add base.txt
    git -C "$repo" commit -q -m "chore: base" -s
    git -C "$repo" branch base
    printf '%s\n' "$repo"
}

# Both branches change the same line, so the merge stops for a resolution.
# The caller resolves the conflict and commits the merge itself.
conflicted_repo() {
    local name=$1
    local repo
    repo=$(new_repo "$name")
    git -C "$repo" switch -q -c topic
    printf 'topic\n' > "$repo/conflict.txt"
    git -C "$repo" add conflict.txt
    git -C "$repo" commit -q -m "feat: change the file on topic" -s
    git -C "$repo" switch -q main
    printf 'main\n' > "$repo/conflict.txt"
    git -C "$repo" add conflict.txt
    git -C "$repo" commit -q -m "feat: change the file on main" -s
    if git -C "$repo" merge -q --no-ff --no-edit topic >/dev/null 2>&1; then
        echo "fixture error: merge did not conflict" >&2
        return 1
    fi
    printf 'main\n' > "$repo/conflict.txt"
    git -C "$repo" add conflict.txt
    printf '%s\n' "$repo"
}

# One parent holds a binary attribute for the conflicted file, the other
# treats it as text. The merge conflicts because the binary side cannot merge,
# and the resolution is the text-mode three-way merge of the two sides: one
# parent's line 1 and the other parent's line 3. Reading attributes from the
# checked-out merge commit lets a replay see the text attribute and call the
# merge routine, even though neither parent could merge this file that way.
binary_conflict_repo() {
    local name=$1
    local repo
    repo=$(new_repo "$name")
    printf '*.dat binary\n' > "$repo/.gitattributes"
    printf 'one\ntwo\nthree\n' > "$repo/conflict.dat"
    git -C "$repo" add .gitattributes conflict.dat
    git -C "$repo" commit -q -m "feat: add a binary-attributed file" -s
    git -C "$repo" branch -f base main
    git -C "$repo" switch -q -c topic
    printf '*.dat text\n' > "$repo/.gitattributes"
    printf 'one\ntwo\nTHREE\n' > "$repo/conflict.dat"
    git -C "$repo" add .gitattributes conflict.dat
    git -C "$repo" commit -q -m "feat: treat the file as text on topic" -s
    git -C "$repo" switch -q main
    printf 'ONE\ntwo\nthree\n' > "$repo/conflict.dat"
    git -C "$repo" add conflict.dat
    git -C "$repo" commit -q -m "feat: change the file on main" -s
    if git -C "$repo" merge -q --no-ff --no-edit topic >/dev/null 2>&1; then
        echo "fixture error: merge did not conflict" >&2
        return 1
    fi
    printf '*.dat text\n' > "$repo/.gitattributes"
    printf 'ONE\ntwo\nTHREE\n' > "$repo/conflict.dat"
    git -C "$repo" add .gitattributes conflict.dat
    printf '%s\n' "$repo"
}

expect() {
    local expected=$1 name=$2 repo=$3
    local status
    set +e
    last_output=$(cd "$repo" && bash "$checker" base..HEAD 2>&1)
    status=$?
    set -e
    if (( status == expected )); then
        echo "ok - $name"
    else
        echo "not ok - $name (expected exit $expected, got $status)"
        printf '%s\n' "$last_output"
        failures=$((failures + 1))
    fi
}

require_output() {
    local pattern=$1 name=$2
    if [[ "$last_output" != *"$pattern"* ]]; then
        echo "not ok - $name (output did not contain: $pattern)"
        failures=$((failures + 1))
    fi
}

repo=$(new_repo routine-merge)
git -C "$repo" switch -q -c topic
printf 'topic\n' > "$repo/topic.txt"
git -C "$repo" add topic.txt
git -C "$repo" commit -q -m "feat: add a topic change" -s
git -C "$repo" switch -q main
printf 'main\n' > "$repo/main.txt"
git -C "$repo" add main.txt
git -C "$repo" commit -q -m "feat: add a main change" -s
git -C "$repo" merge -q --no-ff --no-edit topic >/dev/null 2>&1
expect 0 "a routine --no-ff merge of a signed branch passes" "$repo"

repo=$(conflicted_repo conflict-unsigned)
git -C "$repo" commit -q --no-edit
if [[ -n "$(git -C "$repo" diff-tree --cc -r --no-commit-id HEAD)" ]]; then
    echo "fixture error: the combined diff should be empty" >&2
    exit 1
fi
expect 1 "a conflict resolved by keeping one parent's version, unsigned, fails" "$repo"
require_output "has no DCO Signed-off-by trailer" "the conflict failure keeps its message"

repo=$(conflicted_repo conflict-signed)
git -C "$repo" commit -q -s --no-edit
expect 0 "the same conflict resolution, signed, passes" "$repo"

repo=$(binary_conflict_repo binary-conflict-unsigned)
git -C "$repo" commit -q --no-edit
expect 1 "a binary conflict resolved as a text merge, unsigned, fails" "$repo"
require_output "has no DCO Signed-off-by trailer" "the binary conflict failure keeps its message"

repo=$(binary_conflict_repo binary-conflict-signed)
git -C "$repo" commit -q -s --no-edit
expect 0 "the same binary conflict resolution, signed, passes" "$repo"

repo=$(new_repo clean-merge)
path="$repo/both.txt"
printf 'one\ntwo\nthree\nfour\nfive\n' > "$path"
git -C "$repo" add both.txt
git -C "$repo" commit -q -m "feat: add the shared file" -s
git -C "$repo" branch -f change main
git -C "$repo" switch -q -c topic main
printf 'ONE\ntwo\nthree\nfour\nfive\n' > "$path"
git -C "$repo" add both.txt
git -C "$repo" commit -q -m "feat: change the first line on topic" -s
git -C "$repo" switch -q change
printf 'one\ntwo\nthree\nfour\nFIVE\n' > "$path"
git -C "$repo" add both.txt
git -C "$repo" commit -q -m "feat: change the last line on change" -s
git -C "$repo" merge -q --no-ff --no-edit topic >/dev/null 2>&1
if [[ -z "$(git -C "$repo" diff-tree --cc -r --no-commit-id --name-only HEAD)" ]]; then
    echo "fixture error: both parents should touch both.txt" >&2
    exit 1
fi
expect 0 "a clean merge that changes a file both parents changed passes" "$repo"

repo=$(new_repo unsigned-author)
printf 'unsigned\n' > "$repo/unsigned.txt"
git -C "$repo" add unsigned.txt
git -C "$repo" commit -q -m "feat: add an unsigned change"
expect 1 "an unsigned authored commit fails" "$repo"
require_output "has no DCO Signed-off-by trailer" "the authored failure keeps its message"

repo=$(new_repo octopus)
for name in one two; do
    git -C "$repo" switch -q -c "$name" main
    printf '%s\n' "$name" > "$repo/$name.txt"
    git -C "$repo" add "$name.txt"
    git -C "$repo" commit -q -m "feat: add the $name branch" -s
done
git -C "$repo" switch -q main
git -C "$repo" merge -q --no-ff --no-edit one two >/dev/null 2>&1
expect 1 "an unsigned octopus merge fails" "$repo"

if (( failures > 0 )); then
    echo "$failures test(s) failed" >&2
    exit 1
fi
echo "all DCO check tests passed"
