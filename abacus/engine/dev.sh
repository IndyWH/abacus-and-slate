#!/bin/bash
# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# Checks the proofs of what changed. Only `bazel build //:engine` gives a verdict.
cd "$(dirname "$0")"
timeout 290 bazel run //:engine.dev -- "$@" > ../../logs/dev.log 2>&1
grep -vE '^\[|^INFO|^Loading|^Analy|^Computing|^Target|^  bazel-bin|^$' ../../logs/dev.log
