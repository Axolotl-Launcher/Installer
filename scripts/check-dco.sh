#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Axolotl Team
# SPDX-License-Identifier: GPL-3.0-only

set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 <revision-range>" >&2
    exit 2
fi

range=$1
status=0
work_dir=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/dco-check.XXXXXX")
trap 'rm -rf "$work_dir"' EXIT
index_file="$work_dir/index"

# A routine merge has exactly two parents and a tree that a fresh automatic
# merge reproduces. A merge that resolves a conflict, keeps one parent's
# version of a conflicted file, adds content, or combines more than two
# parents certifies that content like an authored commit.
# `git merge-tree --write-tree` needs git 2.38 or newer; the DCO job runs on
# ubuntu-24.04, whose runner image ships git 2.56.1. `git --attr-source`
# needs git 2.41 or newer, so the replay reads attributes from the first
# parent instead of the checkout: a merge that also rewrites attrs, such as
# turning a file from binary to text, must not replay as routine. The
# throwaway index keeps the check out of the checkout.
while read -r sha; do
    read -r -a fields <<< "$(git rev-list --parents -n 1 "$sha")"
    if (( ${#fields[@]} == 3 )); then
        rm -f "$index_file"
        if merge_tree=$(GIT_INDEX_FILE="$index_file" git --attr-source="${fields[1]}" \
            merge-tree --write-tree --no-messages "${fields[1]}" "${fields[2]}"); then
            if [[ "${merge_tree%%$'\n'*}" == "$(git rev-parse "$sha^{tree}")" ]]; then
                continue
            fi
        fi
    fi
    if ! git log -1 --format=%B "$sha" | grep -qE '^Signed-off-by: .+ <.+@.+>$'; then
        echo "::error::$sha has no DCO Signed-off-by trailer"
        status=1
    fi
done < <(git rev-list "$range")

exit "$status"
