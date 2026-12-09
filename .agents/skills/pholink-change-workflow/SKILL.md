---
name: pholink-change-workflow
description: >-
  Use before editing, adding, removing, renaming, or refactoring any code in
  PhoLink, or whenever enforcing the CodeGraph-first change workflow.
---

# Changing code in PhoLink

Every code change starts from CodeGraph: it shows callers, callees, and routes that grep misses. (In Claude Code, `.claude/hooks/codegraph_gate.py` enforces this automatically; in Antigravity, follow these steps yourself before editing or committing.)

## Steps

1. **Baseline**: load `pholink-regression` and run `bash .claude/skills/pholink-regression/check.sh` before the first edit.
2. **Locate**: load the skill for the area from the table below. It names the symbols and invariants to check.
3. **Explore**: call the `codegraph_explore` MCP tool (or run `codegraph explore "SymbolA SymbolB"`) with symbol names rather than a vague sentence. For detailed inspection of each file to change, use `codegraph node -f <path>` (with `--offset`/`--limit` for long files) or `read_file` for files CodeGraph does not index.
4. **Blast radius**: check callers and impact (`codegraph_explore` includes blast radius; for deeper checks run `codegraph impact <symbol>` and `codegraph callers <symbol>`). List everything that must change together before making the first edit.
5. **Test first** where behavior changes, then make the smallest clean edit.
6. **Verify & sync**: run `codegraph sync -q . && codegraph affected <changed files>`, then run `check.sh` again and compare with the baseline (`pholink-regression`), plus the relevant commands from `pholink-build-test`. Before finishing the session, run `if [ -d .codegraph ]; then codegraph index; fi`.
7. **Report** clearly what ran and passed, and what could not be built or verified here (such as Windows-only agent code).

| Area | Skill |
|---|---|
| Where things live, how parts connect | `pholink-architecture` |
| Who gets in, local channels, packages, release | `pholink-release-security` |
| Commands, isolation, missing libraries | `pholink-build-test` |
| Capture, encoders, sound, injected input | `pholink-media` |
| The browser's page, data channels | `pholink-clients` |
| Services, config, packaging | `pholink-platforms` |
| Bugs already known or suspected | `pholink-known-issues` |
| Proving a change broke nothing else | `pholink-regression` |
| Taking fixes from upstream `collyn/lunaris` | `pholink-upstream-sync` |

## What CodeGraph does not see

- QML, shell scripts, PowerShell, NSIS, CSS, HTML, `Cargo.toml`: read and grep them after looking at the code that uses them via CodeGraph.
- String contracts: JSON keys, data channel labels, IPC message names. Also run `git grep` on the string.
- `cfg(target_os)` code: indexed by CodeGraph, but this machine compiles only its own OS (Linux).

## If CodeGraph is unavailable

If `codegraph` is missing or broken, tell the user rather than silently working around it. Turning off the Claude gate hook (`LUNARIS_SKIP_CODEGRAPH=1`) is always the user's decision.
