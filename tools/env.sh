# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# What build.sh and checks.sh share. They run it with `source`.
set -uo pipefail
# Rattle needs the GNU command line tools. If they are not the default ones, put links to them in ~/.cache/rattle-gnubin.
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$HOME/.cache/rattle-gnubin:$PATH"
# Built programs hold the paths of their source files. This keeps the home folder's name out of them.
export RUSTFLAGS="--remap-path-prefix=$HOME=~ ${RUSTFLAGS:-}"
mkdir -p bin logs

# Rattle is expected beside this folder. To use another copy: RATTLE=/some/where/rattle/rattle ./build.sh
rattle_option=()
if [ -n "${RATTLE:-}" ]; then rattle_option=("--override_module=rattle=$(realpath "$RATTLE")"); fi

# Hides the names of the home folder and of the user.
scrub() { sed -u -e "s#$HOME#~#g" -e "s#_bazel_$(id -un)#_bazel_user#g"; }

# step NAME COMMAND.. runs the command, with its output in logs/NAME.log, and says how it went.
step() {
  local log=logs/$1.log start=$SECONDS; shift
  if "$@" 2>&1 | scrub > "$log"; then
    echo "ok     $log ($((SECONDS - start)) s)"
  else
    echo "WRONG  $log"; tail -n 25 "$log"; return 1
  fi
}

# Waits for every step that was started with `&`. Fails if one of them did.
wait_for_all() {
  local job failed=0
  for job in $(jobs -p); do wait "$job" || failed=1; done
  return $failed
}
