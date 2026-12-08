#!/usr/bin/env bash
# The facts of a review that need no judgement: runs the checks of the parts a change
# touches and prints their exit codes, the size, the tests it touched, the
# traceability of its requirements and the screenshots that differ.
#
#   review-facts.sh [--fast] <base> [REQ_ID...]
#
# <base> is the commit the change started from, or a snapshot of snap.sh. --fast runs
# `./check.sh --fast` instead of the full script and leaves out the screenshots, for
# a re-check that is not the last pass. Exits with 1 when a check failed.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

fast=
if [ "${1:-}" = --fast ]; then fast=--fast; shift; fi
base=${1:?usage: review-facts.sh [--fast] <base> [REQ_ID...]}
shift
snap=.claude/scripts/snap.sh
files=$($snap "$base" --name-only)
failed=0

# run <name> <command...>: the exit code, and the end of the output when it failed
run() {
    local log; log=$(mktemp)
    if "${@:2}" > "$log" 2>&1; then
        echo "$1: exit 0"
    else
        echo "$1: exit $? (log: $log)"; tail -n 30 "$log"; failed=1
    fi
}
touches() { grep -qE "$1" <<< "$files"; }

echo "## Checks"
if touches '^(blip|kit|mcp|proto)/|^Cargo'; then run "./check.sh${fast:+ $fast}" ./check.sh $fast; fi
if touches '^(outpost|proto)/'; then run "outpost pytest" sh -c 'cd outpost && uv run pytest'; fi
if touches '^(sonde|proto)/'; then
    run "sonde build and ctest" sh -c 'cmake -S sonde -B sonde/build -DCMAKE_BUILD_TYPE=Release -DSONDE_WERROR=ON &&
        cmake --build sonde/build --parallel && ctest --test-dir sonde/build --output-on-failure'
fi
run "make html with trace check" make -C doc html

echo; echo "## Size"
.claude/skills/lean-review/loc.sh "$base"

echo; echo "## Tests the change touched"
tests=('*tests.rs' '*/tests/*.rs' '*test_*.py' 'sonde/tests/*')
$snap "$base" --stat -- "${tests[@]}"
names() { $snap "$base" -- "${tests[@]}" | grep -E "^$1.*\b(fn|def) +\w+" | grep -oE '(fn|def) +\w+' | sort -u; }
gone=$(comm -23 <(names -) <(names '\+'))
echo "test functions removed or renamed: ${gone:-none}" | tr '\n' ' '; echo

if [ $# -gt 0 ]; then
    echo; echo "## Traceability"
    python3 doc/trace.py table "$@"
fi

if [ -z "$fast" ] && touches '^(blip|kit)/'; then
    echo; echo "## Screenshots against the committed ones"
    doc/shots.sh || failed=1
fi
exit $failed
