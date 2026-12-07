#!/usr/bin/env bash
# A snapshot of the working tree, new files included, without touching the index.
#
#   snap.sh                     print its tree id; note it
#   snap.sh <id> [diff option]  diff an earlier snapshot or a commit against now,
#                               e.g. `snap.sh <id> --stat`
set -euo pipefail
now=$(GIT_INDEX_FILE="$(mktemp -u)" sh -c 'git read-tree HEAD && git add -A && git write-tree')
if [ $# -eq 0 ]; then
    echo "$now"
else
    git diff "$1" "$now" "${@:2}"
fi
