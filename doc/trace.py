#!/usr/bin/env python3
"""Checks the traceability of the requirements from the needs.json of the last
`make html`, and sets their status.

    trace.py                    check all needs; `make html` runs this
    trace.py table ID...        what tests and traces each requirement, for a review
    trace.py set STATUS ID...   set the status in the rst files; the stakeholder needs
                                of the requirements follow

The check fails on a finding that is not in trace-baseline.txt (the gaps known when
the check was added), and on a baseline line that no longer applies: remove it.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

DOC = Path(__file__).parent
NEEDS = DOC / "_build/html/needs.json"
BASELINE = DOC / "trace-baseline.txt"
DONE = ("implemented", "verified")


def load() -> dict:
    if not NEEDS.exists():
        sys.exit("no needs.json: run `cd doc && make html` first")
    data = json.loads(NEEDS.read_text())
    return data["versions"][data["current_version"]]["needs"]


def code_names() -> set[str]:
    """The names of the functions in the Rust and Python code."""
    found = subprocess.run(
        ["git", "grep", "--untracked", "-hoE", r"\b(fn|def) +\w+", "--", "*.rs", "*.py"],
        cwd=DOC.parent, capture_output=True, text=True, check=True,
    ).stdout
    return {line.split()[-1] for line in found.splitlines()}


def named_tests(need: dict) -> list[str]:
    """The test functions a test case names: ``path::name``, or a bare name of four
    words or more (shorter ones are tokens and fields)."""
    names = []
    for literal in re.findall(r"``([^`]+)``", need["content"]):
        name = literal.rsplit("::", 1)[-1]
        if re.fullmatch(r"[a-z]\w*", name) and ("::" in literal or name.count("_") >= 3):
            names.append(name)
    return names


def findings(needs: dict) -> list[str]:
    in_arch = {i for n in needs.values() if n["type"] == "arch" for i in n["satisfies"]}
    names = code_names()
    out = []
    for i, n in sorted(needs.items()):
        if n["status"] == "rejected":
            continue
        if n["type"] == "req":
            tests = [needs[t] for t in n["verifies_back"]]
            if not tests:
                out.append(f"{i}: no test verifies it")
            if not any(s.startswith("STK_") for s in n["satisfies"]):
                out.append(f"{i}: satisfies no stakeholder need")
            if i not in in_arch:
                out.append(f"{i}: no architecture element satisfies it")
            if n["status"] in DONE:
                out += [f"{i}: is {n['status']}, its test {t['id']} is {t['status']}"
                        for t in tests if t["status"] not in DONE]
        elif n["type"] == "test":
            if n["status"] != "draft" and "TODO" in n["content"]:
                out.append(f"{i}: is {n['status']} and still has a TODO")
            out += [f"{i}: names the test {name}, which is not in the code"
                    for name in named_tests(n) if name not in names]
        elif n["type"] == "stk" and n["status"] in DONE:
            out += [f"{i}: is {n['status']}, its requirement {r} is {needs[r]['status']}"
                    for r in n["satisfies_back"] if needs[r]["status"] not in DONE + ("rejected",)]
    return out


def check(needs: dict) -> int:
    found = set(findings(needs))
    known = set(BASELINE.read_text().splitlines())
    new, gone = sorted(found - known), sorted(known - found)
    for line in new:
        print(f"trace: {line}")
    for line in gone:
        print(f"trace: no longer applies, remove from {BASELINE.name}: {line}")
    return 1 if new or gone else 0


def table(needs: dict, ids: list[str]) -> int:
    in_arch = {i: n["id"] for n in needs.values() if n["type"] == "arch" for i in n["satisfies"]}
    names = code_names()
    print("| Requirement | Status | Tests | Named tests in the code | STK | ARCH |")
    print("|---|---|---|---|---|---|")
    for i in ids:
        n = needs[i]
        tests = [needs[t] for t in n["verifies_back"]]
        named = [name for t in tests for name in named_tests(t)]
        missing = [name for name in named if name not in names]
        todo = any("TODO" in t["content"] for t in tests)
        print(f"| {i} | {n['status']} "
              f"| {', '.join(t['id'] + ' ' + t['status'] for t in tests) or 'none'} "
              f"| {len(named) - len(missing)} of {len(named)}"
              f"{', missing ' + ', '.join(missing) if missing else ''}{', TODO left' if todo else ''} "
              f"| {', '.join(s for s in n['satisfies'] if s.startswith('STK_')) or 'none'} "
              f"| {in_arch.get(i, 'none')} |")
    return 0


def status_line(need: dict) -> tuple[Path, list[str], int]:
    """The rst file of a need, its lines and the index of its `:status:` line."""
    path = DOC / "source" / (need["docname"] + ".rst")
    lines = path.read_text().splitlines(keepends=True)
    at = next(k for k, line in enumerate(lines) if line.strip() == f":id: {need['id']}")
    # the options of the need follow its directive line, in any order
    while not lines[at - 1].lstrip().startswith(".. "):
        at -= 1
    while not lines[at].strip().startswith(":status:"):
        at += 1
    return path, lines, at


def status(need: dict) -> str:
    """The status in the rst file, which may be newer than needs.json."""
    _, lines, at = status_line(need)
    return lines[at].split(":status:")[1].strip()


def write_status(need: dict, new: str) -> None:
    path, lines, at = status_line(need)
    lines[at] = re.sub(r"(:status:).*", rf"\1 {new}", lines[at])
    path.write_text("".join(lines))
    print(f"{need['id']}: {new}")


def set_status(needs: dict, new: str, ids: list[str]) -> int:
    unknown = [i for i in ids if i not in needs]
    if unknown:
        sys.exit(f"not in needs.json (run `make html` first?): {' '.join(unknown)}")
    for i in ids:
        write_status(needs[i], new)
    # a stakeholder need is implemented when all its requirements are, and not before
    for s in sorted({s for i in ids for s in needs[i]["satisfies"] if s.startswith("STK_")}):
        reqs = [status(needs[r]) for r in needs[s]["satisfies_back"]]
        want = "implemented" if all(r in DONE + ("rejected",) for r in reqs) else "approved"
        if (status(needs[s]) in DONE) != (want == "implemented"):
            write_status(needs[s], want)
    print("run `make html` to check the result")
    return 0


def main(args: list[str]) -> int:
    needs = load()
    if not args:
        return check(needs)
    if args[0] == "set" and len(args) > 2:
        return set_status(needs, args[1], args[2:])
    if args[0] == "table" and len(args) > 1:
        newest = max(p.stat().st_mtime for p in (DOC / "source/requirements").rglob("*.rst"))
        if newest > NEEDS.stat().st_mtime:
            sys.exit("needs.json is older than the requirements: run `cd doc && make html` first")
        return table(needs, args[1:])
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
