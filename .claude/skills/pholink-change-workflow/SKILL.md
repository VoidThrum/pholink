---
name: pholink-change-workflow
description: Use when editing, adding, removing, renaming or refactoring any code in this repository, or when an edit or commit is refused with the message "Blocked - ask CodeGraph about this code".
---

# Changing code in PhoLink

Every code change starts from CodeGraph: it shows callers, callees and routes that grep misses. A hook (`.claude/hooks/codegraph_gate.py`) refuses edits and commits of files it has not shown in this session.

## Steps

1. **Baseline**: load `pholink-regression` and run its `check.sh` before the first edit.
2. **Locate**: load the skill for the area (table below). It names the symbols to ask for.
3. **Ask**: `codegraph explore "SymbolA SymbolB"` with symbol names, not a sentence. Then `codegraph node -f <path>` for each file to change (`--offset`/`--limit` for long ones).
4. **Blast radius**: `codegraph impact <symbol>` and `codegraph callers <symbol>`. List what must change together before the first edit.
5. **Test first** where behaviour changes; then the smallest edit.
6. **After**: `codegraph sync -q . && codegraph affected <changed files>`, then `check.sh` again and compare with the baseline (`pholink-regression`).
7. **Report** what ran, and what could not be built here.

| Area | Skill |
|---|---|
| Where is it, how do parts connect | pholink-architecture |
| Who gets in, local channels, packages, release | pholink-release-security |
| Commands, isolation, missing libraries | pholink-build-test |
| Capture, encoders, sound, injected input | pholink-media |
| The browser's page, data channels | pholink-clients |
| Services, config, packaging | pholink-platforms |
| Bugs already suspected | pholink-known-issues |
| Proving a change broke nothing else | pholink-regression |
| Taking fixes from the original | pholink-upstream-sync |

## What CodeGraph does not see

- QML, shell, PowerShell, NSIS, CSS, HTML, `Cargo.toml`: Read and grep them, after a CodeGraph look at the code that uses them.
- String contracts: JSON keys, data channel labels. Also `git grep` the string.
- `cfg(target_os)` code: indexed, but this machine compiles only its own.

## When refused

Run the command the message prints, read it, retry. Do not write the file through a script instead: the commit is checked too. Turning the hook off (`LUNARIS_SKIP_CODEGRAPH=1`) is the user's decision. If `codegraph` is missing, tell the user; do not work around it.
