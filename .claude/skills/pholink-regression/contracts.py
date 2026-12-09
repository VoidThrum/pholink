#!/usr/bin/env python3
"""Contracts between files that no compiler or single test crosses.

1. The window's tests talk to a made-up agent and bridge
   (approval-helper/tests/com/lunaris/approval/ApprovalBridge.qml). If the
   real bridge (src/bridge.rs) gains, loses or renames a function, the window
   tests stay green while the real window breaks.
2. The window asks the agent with `cmd` names (qml/*.qml); the agent refuses
   names it does not know (agent/src/web/control.rs `Request`,
   `deny_unknown_fields`).
3. The page sends `type` names of SignalingMessage (common/src/lib.rs).

PHOLINK_ROOT: another tree to look at (to try the check on a changed copy).
Exit 1, one line per difference.
"""
import os
import re
import sys
from pathlib import Path

ROOT = Path(os.environ.get("PHOLINK_ROOT") or Path(__file__).resolve().parents[3])
# Functions only the made-up bridge has: they let a test answer.
FAKE_ONLY = {"answer"}


def read(p):
    return (ROOT / p).read_text(encoding="utf-8")


def camel(s):
    return re.sub(r"_([a-z])", lambda m: m.group(1).upper(), s)


def snake(s):
    return re.sub(r"(?<!^)([A-Z])", r"_\1", s).lower()


def qml_text():
    return [p.read_text(encoding="utf-8") for p in (ROOT / "approval-helper/qml").glob("*.qml")]


bad = []

# 1. real bridge, made-up bridge, and what the QML calls
real = {camel(n) for n in re.findall(r"#\[qinvokable\]\s*fn (\w+)", read("approval-helper/src/bridge.rs"))}
fake = set(re.findall(r"^\s*function (\w+)\(", read("approval-helper/tests/com/lunaris/approval/ApprovalBridge.qml"), re.M))
used = set()
for text in qml_text():
    used |= set(re.findall(r"\bbridge\.(\w+)\(", text))
if not real:
    bad.append("bridge.rs: found no #[qinvokable] (this check needs updating)")
for name in sorted(real - fake):
    bad.append(f"bridge.rs has {name}() that the made-up ApprovalBridge.qml lacks")
for name in sorted(fake - real - FAKE_ONLY):
    bad.append(f"the made-up ApprovalBridge.qml has {name}() that bridge.rs lacks")
for name in sorted(used - real):
    bad.append(f"the window's QML calls bridge.{name}() that bridge.rs lacks")

# 2. commands from the window to the agent
enum = re.search(r"enum Request\s*\{(.*?)\n\}", read("agent/src/web/control.rs"), re.S)
known = {snake(n) for n in re.findall(r"^\s{4}([A-Z]\w*)", enum.group(1), re.M)} if enum else set()
asked = set()
for text in qml_text():
    asked |= set(re.findall(r"\bcmd:\s*\"(\w+)\"", text))
if not known:
    bad.append("control.rs: could not read enum Request (this check needs updating)")
for name in sorted(asked - known):
    bad.append(f"the window asks cmd \"{name}\" that control.rs Request does not know")

# 3. the page to the agent: SignalingMessage keeps its variant names as they are
sig = re.search(r"enum SignalingMessage\s*\{(.*?)\n\}", read("common/src/lib.rs"), re.S)
types = set(re.findall(r"^\s{4}([A-Z]\w*)", sig.group(1), re.M)) if sig else set()
if not types:
    bad.append("common/src/lib.rs: could not read enum SignalingMessage (this check needs updating)")
sent = set()
for js in (ROOT / "agent/src/web/page").glob("*.js"):
    if not js.name.startswith("xterm"):
        sent |= set(re.findall(r"\btype:\s*['\"]([A-Z]\w*)['\"]", js.read_text(encoding="utf-8")))
for name in sorted(sent - types):
    bad.append(f"the page sends type '{name}' that SignalingMessage does not have")

for line in bad:
    print("FAIL  " + line)
print("contracts:", "DIFFERENT" if bad else "same", f"({len(real)} bridge functions, {len(asked)} window commands, {len(types)} messages)")
sys.exit(1 if bad else 0)
