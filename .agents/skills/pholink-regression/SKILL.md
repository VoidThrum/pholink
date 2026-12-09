---
name: pholink-regression
description: >-
  Use when fixing a bug, adding behaviour or refactoring in PhoLink and another
  feature must not break, before saying a change is done, or when a fix in one
  place may reach another (page, agent, window, media, packages).
---

# A fix here must not break something there

Most breakage in this project crosses a file boundary that no compiler sees: the page and the agent, the window and its made-up test bridge, the agent and an older page already on GitHub. So: measure before, change, measure after, compare.

## Steps

1. **Baseline, before the first edit**: `bash .claude/skills/pholink-regression/check.sh` (about 6 minutes; `--session` adds a real session in a browser, run it for the changes marked below). Keep its list. A step already red is not yours; say so at the end.
2. **Who shares it**: `codegraph impact <symbol>`, `codegraph callers <symbol>`. For strings (JSON keys, `cmd`, `type`, channel labels, QML property names, config keys): `git grep -n '<string>'`. `graphify explain "<name>"` and `graphify path "<A>" "<B>"` show what else connects across modules (`graphify-out/`, code only, rebuilt by `graphify update .`). Then the table below: every row the change touches is a row to run and to watch.
3. **A row with no guard**: write the test that pins today's behaviour first, and see it pass. Then change.
4. **A bug**: the failing test first, in the layer where the bug lives; after the fix, take the fix out once and see the test fail (a test never seen failing proves nothing).
5. **Both sides together**: a name, field or format used on two sides changes on both in one change. A page change must still speak to every released agent (the page is published at each push to main).
6. **After**: `codegraph sync -q . && codegraph affected <changed files>`, then `check.sh` again. Compare with the baseline line by line.
7. **Report**: baseline and after, what was not run (the last line of `check.sh` names it).

## What `check.sh` runs

| Step | What | Catches |
|---|---|---|
| hooks | gate tests | the workflow's own hooks |
| contracts | `contracts.py`: real window bridge vs the made-up one, window `cmd` vs agent `Request`, page `type` vs `SignalingMessage` | the window tests staying green while the real window breaks |
| page | `agent/tests/page/run.sh` | page modules without DOM |
| libraries, helper | common, updater, approval-channel, approval-helper | formats, channels, update checks |
| window | `approval-helper/tests/run.sh` (made-up agent) | the window's behaviour |
| agent | agent lib tests, isolated | who gets in, sessions, terminal, files |
| media | media lib tests and `media/tests/x11.sh` | capture, colour, injected input on X11 |
| windows-channel | `cargo check` for Windows of approval-channel only | nothing else of Windows |
| session (opt) | a real session in Chrome on a virtual screen | the page's viewer, pairing, sign-in, pictures, input, races |

## Feature map

What guards each feature, and the hole in it. Test names are in the files; ask CodeGraph for a feature's tests with `codegraph affected <file>`.

| Feature | Code | Guarded by | Not guarded |
|---|---|---|---|
| Pairing, password, sign-in, revoke, passkey | `access.rs`, `listener.rs`, `control.rs`, `app.js`, `way.js`, `bind.js`, `passkey.js` | `access.rs` (43), listener tests, `bind/way/passkey.test.mjs`, session | sign-in screen of `app.js` only by the session |
| One device in control, takeover, look only | `listener.rs` `Controller`, `queue.rs` | listener tests (`audit_*`, `who_may_only_look…`), `queue.rs` | |
| Mouse, keyboard, touch | `input.js`, `touch.js`, `phone.js`, `bridge.rs` `InboundPacket`, `keys.rs`, `media/src/input.rs` | `input/touch/sendkeys.test.mjs`, `keys.rs`, media input, session (real X events) | `phone.js`, `keysmenu.js`; Wayland, Windows input |
| Picture, encoder, bitrate | `bridge.rs`, `media_hub.rs`, `media/src/encode`, `viewer.js` | media tests, session (pixel check) | all Windows encoders, real GPUs, `viewer.js` apart from the session |
| Terminal | `shell.rs`, `terminal.rs`, `terminal.js`, `guard.js` | `shell.rs` (49), listener `terminal`, `shell/guard.test.mjs`, window | `terminal.rs` has no tests of its own |
| Files received | `files.rs`, `inbox.rs`, `files.js`, `ApprovalDialog.qml` | listener `files`, `inbox.rs`, `files.test.mjs`, window `test_files` | `files.rs` alone |
| Chat | `chat.rs`, `chat.js` | `chat.rs`, listener `the_chat…`, window `test_theChat` | `chat.js` |
| Wake the screen, wake others | `wake.rs`, `wol.rs`, `wake.js`, `others.js` | their tests, `wake/others.test.mjs` | |
| Telling the person they are controlled | `remind.rs`, `Main.qml` | `remind.rs` (11), window `test_theBanner*`, `test_nobodyIsControlledWithoutKnowing` | desktops that drop notifications |
| Window: devices, settings, log, update | `Main.qml`, `bridge.rs`, `pending.rs`, `update.rs` | window (31), `contracts.py` | the real window over a real agent: only by hand |
| Texts | `text.js` `t()` | `text.test.mjs` finds what is missing | wording itself |
| Update and signing | `updater/`, `update.rs` | updater (21) | the real key does not exist yet |
| Packages | `scripts/packaging/` | `smoke-deb.sh` in a clean container (`pholink-build-test`), CI | NSIS, Windows service, never run here |

Run `--session` when the change touches `viewer.js`, `app.js`, `way.js`, `phone.js`, `bridge.rs`, `media_hub.rs`, `listener.rs`, encoders or capture. A change of the page's look: see `pholink-clients`.

## Flaky here (not a regression until it fails twice)

- `web::shell::` tests fail now and then on a busy computer when run beside others; `check.sh` runs them alone, one at a time, and tries once more. The log shows `RETRY` when that happened.
- The window test `test_aTerminalIsAcceptedWithTheMouseOnly` failed once in a full run and passed alone (4 of 4). Run it alone: `cd approval-helper/tests && QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software qmltestrunner6 -import . -input tst_window.qml Window::<name>`.

## Rationalizations

| Thought | Reality |
|---|---|
| "Only the page changed" | The page is published to everybody at the push, and must speak to every released agent. |
| "The window tests pass" | They run against a made-up bridge: `contracts` and the real window decide. |
| "codegraph affected shows nothing" | It does not see QML, JS strings, JSON keys or config. `git grep` the string. |
| "It was red before" | Then the baseline says which, and you say it at the end. |
| "Windows code compiles in CI" | It was never run. Say "not verified". |
