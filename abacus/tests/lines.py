# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Nine lines, and what the engine has to answer."""
import subprocess
import sys
from pathlib import Path

ENGINE = Path(__file__).resolve().parents[2] / 'bin' / 'abacus-engine'
LINES = {
    '2 + 3 * 4': '14',
    '(2 + 3) * 4': '20',
    '7 / 2': '3',
    '7 rem 2': '1',
    '-7 / 2': '-3',
    '-5 + 2': '-3',
    '7 / 0': 'Error: divide by zero',
    '9223372036854775807 + 1': 'Error: too large',
    '2 + + 3': 'Error: cannot read',
}
wrong = 0
for line, want in LINES.items():
    run = subprocess.run([ENGINE], input=f'{line}\n', capture_output=True, text=True)
    right = (run.returncode, run.stdout) == (0, want + '\n')
    wrong += not right
    print(f'{line:<26} -> {run.stdout.strip():<24} {"ok" if right else "WRONG, expected " + want}')
print(f'{len(LINES)} lines, {wrong} wrong')
sys.exit(bool(wrong))
