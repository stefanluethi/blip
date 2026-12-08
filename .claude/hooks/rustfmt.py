#!/usr/bin/env python3
"""Formats the Rust files Claude changed, so that `cargo fmt --check` in check.sh does
not fail and cost a turn. rustfmt also formats the modules a file declares.

Runs as a PostToolUse hook on Edit, Write and Bash. After Bash (a script or `sed` that
edits) it formats the files git sees as changed and that were written since its last
run. It reads the hook input as JSON on stdin and never blocks: a file that does not
parse yet stays as it is.
"""

import hashlib
import json
import os
import subprocess
import sys
import tempfile

data = json.load(sys.stdin)
path = data.get("tool_input", {}).get("file_path")
if path:
    paths = [path]
else:
    cwd = data.get("cwd") or "."
    stamp = os.path.join(tempfile.gettempdir(), "rustfmt-hook-" + hashlib.sha1(cwd.encode()).hexdigest()[:12])
    since = os.path.getmtime(stamp) if os.path.exists(stamp) else 0
    open(stamp, "w").close()
    changed = subprocess.run(
        ["git", "ls-files", "-m", "-o", "--exclude-standard", "--", ":/*.rs"],
        cwd=cwd, capture_output=True, text=True,
    ).stdout.splitlines()
    paths = [p for p in (os.path.join(cwd, c) for c in changed) if os.path.exists(p) and os.path.getmtime(p) >= since]
paths = [p for p in paths if p.endswith(".rs")]
if paths:
    subprocess.run(["rustfmt", "--edition", "2024", *paths], capture_output=True)
