#!/usr/bin/env bash
# Every test that can run on this computer, isolated, one line of result each.
# Run before the first edit (the baseline) and again after the last one.
#
# Usage: bash .claude/skills/pholink-regression/check.sh [--session]
#   --session  also builds a release and runs a real session (virtual screen,
#              dev-chrome); takes many minutes.
# Exit 0: nothing failed. Logs: ~/.cache/pholink-check/<name>.log
set -u
case "${1:-}" in ""|--session) ;; *) sed -n '2,8p' "$0"; exit 2 ;; esac
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/pholink-target}"
export PKG_CONFIG_PATH="${PKG_CONFIG_PATH:-$HOME/.cache/lunaris-ffmpeg/lib/pkgconfig}"
export QMAKE="${QMAKE:-/usr/bin/qmake6}"
LOGS="$HOME/.cache/pholink-check"
rm -rf "$LOGS"; mkdir -p "$LOGS"
# Short: socket paths are limited to 107 bytes.
APART="$(mktemp -d /tmp/pl.XXXXXX)"; mkdir -m 700 "$APART/h" "$APART/r"
trap 'rm -rf "$APART"' EXIT
BAD=0

step() { # name, command...
    local name="$1" from=$SECONDS; shift
    # A subshell: a step that changes directory must not move the next one.
    if ( "$@" ) > "$LOGS/$name.log" 2>&1; then
        printf 'ok    %-16s %4ss\n' "$name" "$((SECONDS - from))"
    else
        printf 'FAIL  %-16s %4ss  %s\n' "$name" "$((SECONDS - from))" "$LOGS/$name.log"; BAD=1
    fi
}

# The test program cargo builds for "$@", printed as a path.
built() {
    cargo test --no-run --message-format=json "$@" |
        python3 -I -c '
import json, sys
found = [m["executable"] for m in map(json.loads, sys.stdin)
         if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]]
print(found[-1]) if found else sys.exit(1)'
}

hooks() { python3 .claude/hooks/test_codegraph_gate.py && python3 .claude/hooks/test_text_gate.py; }

# Some tests look at file owners and processes, which bwrap's user namespace
# changes, and the shell's tests sweep the process table and fail when the
# other tests run beside them (they pass alone): those run outside it, with
# the empty environment alone, one at a time.
SHELL_TESTS=web::shell::
OWNER_TESTS=(capture::drm_service::auth::tests::trusted_file_rules
    capture::drm_service::tests::drm_service_capture_end_to_end_with_reconnect)

# No real home, display, sound or input.
empty() {
    env -i PATH="$PATH" HOME="$APART/h" XDG_RUNTIME_DIR="$APART/r" \
        LUNARIS_TEST_NO_LOCAL_INPUT=1 CARGO_MANIFEST_DIR="$ROOT/agent" "$@"
}

agent_tests() {
    local program; program="$(built --locked -p agent --features static-ffmpeg --lib)" || return 1
    cd agent || return 1
    empty bwrap --dev-bind / / --bind /dev/null /dev/uinput --tmpfs /dev/input --die-with-parent \
        "$program" --skip "$SHELL_TESTS" || return 1
    # They time out now and then on a busy computer: a second try, and the log keeps both.
    empty "$program" "$SHELL_TESTS" --test-threads=1 ||
        { echo 'RETRY: the shell tests failed once, trying again'; empty "$program" "$SHELL_TESTS" --test-threads=1; }
}

media_tests() {
    # Not a workspace member: it borrows the lock file for the build.
    local borrowed=0 program rc
    if [ ! -e media/Cargo.lock ]; then cp Cargo.lock media/Cargo.lock; borrowed=1; fi
    program="$(built --manifest-path media/Cargo.toml --lib)"; rc=$?
    [ "$borrowed" = 1 ] && rm -f media/Cargo.lock
    [ "$rc" = 0 ] || return 1
    local skips=() t
    for t in "${OWNER_TESTS[@]}"; do skips+=(--skip "$t"); done
    bwrap --unshare-user --unshare-net --dev-bind / / --dev /dev --tmpfs /run --tmpfs /tmp --die-with-parent \
        --clearenv --setenv PATH "$PATH" --setenv HOME /tmp "$program" "${skips[@]}" || return 1
    empty "$program" --exact "${OWNER_TESTS[@]}" || return 1
    bash media/tests/x11.sh "$program"
}

session() {
    cargo build --release --locked -p agent --features static-ffmpeg &&
        bash agent/tests/session/run.sh "$CARGO_TARGET_DIR/release/pholink"
}

step hooks hooks
step contracts python3 -I .claude/skills/pholink-regression/contracts.py
step page bash agent/tests/page/run.sh
step libraries cargo test --locked -p common -p updater -p approval-channel
step helper cargo test --locked -p approval-helper
step window timeout 600 bash approval-helper/tests/run.sh
step agent agent_tests
step media media_tests
step windows-channel cargo check --locked -p approval-channel --target x86_64-pc-windows-msvc
if [ "${1:-}" = --session ]; then
    step session session
else
    echo 'skip  session          (--session: needed for the page'"'"'s viewer, app, phone, chat, terminal)'
fi
echo 'never checked here: Windows code of agent, media, approval-helper (CI only builds it)'
exit $BAD
