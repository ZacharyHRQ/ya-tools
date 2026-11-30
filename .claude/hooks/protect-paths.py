#!/usr/bin/env python3
"""PreToolUse hook: block edits to paths listed in .claude/protected-paths.

Used for the playbook's feedback-loop play: commit failing tests first, list
them here, then Claude can't edit the tests while making them pass.
"""
import fnmatch
import json
import os
import sys

event = json.load(sys.stdin)
target = event.get("tool_input", {}).get("file_path", "")
root = os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd())
rel = os.path.relpath(os.path.abspath(target), root) if target else ""

try:
    with open(os.path.join(root, ".claude", "protected-paths")) as f:
        patterns = [l.strip() for l in f if l.strip() and not l.startswith("#")]
except FileNotFoundError:
    sys.exit(0)

for pattern in patterns:
    if fnmatch.fnmatch(rel, pattern):
        print(f"Blocked: {rel} is protected by '{pattern}' in .claude/protected-paths. "
              "Change the implementation, not the tests/fixtures. Ask a human to unprotect if the spec changed.",
              file=sys.stderr)
        sys.exit(2)
