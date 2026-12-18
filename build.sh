#!/bin/bash
# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# Builds Abacus and Slate, and checks all their proofs again from scratch. The four programs go to bin/.
# With "quick", proofs that were checked before, and have not changed since, are not checked again.
cd "$(dirname "$0")" || exit 1
source tools/env.sh
quick=${1:-}

prove() { # folder, target
  cd "$1" || return 1
  if [ "$quick" != quick ]; then bazel clean || return 1; fi
  bazel build "${rattle_option[@]}" "//:$2"
}
window() { cd "$1" && cargo build --release --locked; }

echo "Building. The two proofs fail unless every part of them checks."
step abacus-proof prove abacus/engine engine &
step slate-proof prove slate/core editor_core &
step abacus-window window abacus/window &
step slate-window window slate/window &
wait_for_all || { echo "The build failed."; exit 1; }

install abacus/engine/bazel-bin/engine bin/abacus-engine &&
install slate/core/bazel-bin/editor_core bin/slate-core &&
install abacus/window/target/release/abacus bin/abacus &&
install slate/window/target/release/slate bin/slate || exit 1
echo "Done. Open them with bin/abacus and bin/slate."
