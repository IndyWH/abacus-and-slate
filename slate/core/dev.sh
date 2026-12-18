#!/bin/bash
# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# Checks the proofs of what changed. Only `bazel build //:editor_core` gives a verdict.
cd "$(dirname "$0")"
timeout 580 bazel run //:editor_core.dev -- "$@" > ../../logs/dev.log 2>&1
grep -vE '^\[|^INFO|^Loading|^Analy|^Computing|^Target|^  bazel-bin|^$' ../../logs/dev.log
