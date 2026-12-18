#!/bin/bash
# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
# The short form of dev.sh: just the errors and the open goals.
"$(dirname "$0")/dev.sh" "$@" | grep -E '^error|^    goal|^  -->|^ +\| [^ ]|expected|found|⊢' | cut -c1-420
