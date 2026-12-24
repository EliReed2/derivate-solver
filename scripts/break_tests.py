#!/usr/bin/env python3
"""Rule 6 as a script: break each behaviour a test covers, run that test, and
require it to fail. A test that still passes with its behaviour broken does
not cover it. (After Long Time Comin' and Lowballer.)

    python3 scripts/break_tests.py              every break in tests/breaks.json
    python3 scripts/break_tests.py title intro  the breaks whose names hold these words

tests/breaks.json is a list of objects:

    {"name": "an unknown action is refused",
     "file": "crates/core/src/api.rs",
     "find": "other => return Err(...),",
     "replace": "_ => {}",
     "test": "odd_actions_are_refused_by_name",
     "suite": "door"}

"suite" is needed only when two test files hold a test of the same name.

Changed from Builder's script: the breaks run in private copies of the
project, several at a time, so the files here are never touched; and a break
counts as caught only when the named test ran and failed, not when the broken
code did not compile. BREAK_WORKERS sets how many run at once (default: all
the processors but two).

The script exits non-zero when a break leaves its test passing, does not
compile, names a test that does not exist, or is no longer found once in its
file (the break has rotted), and when the list is empty.
"""
import json
import os
import pathlib
import queue
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parents[1]
LIST = ROOT / "tests" / "breaks.json"
LEFT_OUT = shutil.ignore_patterns(
    "target", "dist", ".git", ".venv*", ".claude", "media", "notes", "__pycache__", "node_modules"
)
WORKERS = int(os.environ.get("BREAK_WORKERS", max(1, (os.cpu_count() or 2) - 2)))
LIMIT = 300  # seconds for one break; a break that never ends has not been caught


def suites(name):
    """The test files (or "lib") that hold a test of this name."""
    core = ROOT / "crates" / "core"
    held = re.compile(rf"fn {re.escape(name)}\(")
    out = [p.stem for p in sorted((core / "tests").glob("*.rs")) if held.search(p.read_text())]
    if any(held.search(p.read_text()) for p in (core / "src").rglob("*.rs")):
        out.append("lib")
    return out


def one(b, copies):
    found = [b["suite"]] if "suite" in b else suites(b["test"])
    if len(found) != 1:
        return b["name"], "ROTTED", f"{b['test']} is in {found or 'no test file'}"
    where = ["--lib"] if found[0] == "lib" else ["--test", found[0]]
    copy = copies.get()
    path = copy / b["file"]
    original = path.read_text()
    try:
        if original.count(b["find"]) != 1:
            return b["name"], "ROTTED", f"the text to break appears {original.count(b['find'])} times in {b['file']}"
        path.write_text(original.replace(b["find"], b["replace"]))
        run = subprocess.run(
            ["cargo", "test", "-p", "tool_core", "--quiet", *where, b["test"]],
            cwd=copy, capture_output=True, text=True, timeout=LIMIT,
            env={**os.environ, "CARGO_TARGET_DIR": str(copy / "target"), "CARGO_INCREMENTAL": "1",
                 # unoptimised: each break is compiled once and run once
                 "CARGO_PROFILE_TEST_OPT_LEVEL": "0", "CARGO_PROFILE_TEST_DEBUG": "0"},
        )
    except subprocess.TimeoutExpired:
        return b["name"], "MISSED", f"{b['test']} did not finish in {LIMIT} s"
    finally:
        path.write_text(original)
        copies.put(copy)
    if run.returncode == 0:
        return b["name"], "MISSED", f"{b['test']} still passes with the behaviour broken, or did not run"
    if "test result: FAILED" not in run.stdout:
        errors = [line for line in run.stderr.splitlines() if line.startswith("error")]
        return b["name"], "BROKEN", errors[0] if errors else "the test did not run"
    return b["name"], "caught", ""


def main(words):
    breaks = json.loads(LIST.read_text())
    if words:
        breaks = [b for b in breaks if any(w in b["name"] for w in words)]
    if not breaks:
        sys.exit("no breaks to run: the proof would prove nothing")
    workers = min(WORKERS, len(breaks))
    bad = 0
    with tempfile.TemporaryDirectory(prefix="breaks-") as tmp:
        copies = queue.Queue()
        for n in range(workers):
            copy = pathlib.Path(tmp) / f"copy-{n}"
            shutil.copytree(ROOT, copy, ignore=LEFT_OUT)
            copies.put(copy)
        with ThreadPoolExecutor(workers) as pool:
            for name, how, why in pool.map(lambda b: one(b, copies), breaks):
                bad += how != "caught"
                print(f"  {how}  {name}" + (f": {why}" if why else ""), flush=True)
    print(f"\n{len(breaks) - bad} of {len(breaks)} breaks caught")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main(sys.argv[1:])
