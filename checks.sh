#!/bin/bash
# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# Tests the built programs, in about a minute. Run build.sh first.
# With "all", it also plants mistakes in copies of the code, and the proofs have to refuse each one. That takes
# a few minutes more.
cd "$(dirname "$0")" || exit 1
source tools/env.sh
window_tests() { cd "$1" && cargo test --release --locked; }

step abacus-lines python3 abacus/tests/lines.py &
step abacus-random-lines python3 abacus/tests/random_lines.py 60000 &
step abacus-window-tests window_tests abacus/window &
step slate-random-edits python3 slate/tests/random_edits.py 20000 &
step slate-random-files python3 slate/tests/random_files.py 200 &
step slate-interrupted-saves python3 slate/tests/interrupted_saves.py &
step slate-window-tests window_tests slate/window &
wait_for_all; failed=$?
if [ "${1:-}" = all ]; then
  step abacus-planted-mistakes python3 tests/planted_mistakes.py abacus &
  step slate-planted-mistakes python3 tests/planted_mistakes.py slate &
  wait_for_all || failed=1
fi
[ $failed = 0 ] && echo "All checks passed." || echo "Some checks failed."
exit $failed
