# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Random commands, answered by the core and by `rules.py`. Every reply has to be the same."""
import random
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rules import Model, one_line

CORE = Path(__file__).resolve().parents[2] / 'bin' / 'slate-core'
LETTERS = list('abc xyz') + ['*', '\\', '\n', 'n', ' ', 'é', '文', '😀', '\u0301', '\0', '\r', '\U0010ffff', '\ud7ff', '\ue000']
ODD = ['', ' ', 'undo ', 'redo now', 'Show', 'insert', 'insert plain', 'insert plain ', 'insert plain x a', 'insert bold 0 \\q',
       'insert bold 0 a\\', 'insert loud 0 a', 'insert plain -1 a', 'insert plain 99999999999999999 a', 'insert plain  0 a',
       'insert plain 99999999999999999999999999 a', 'insert plain 007 a', 'delete 1', 'delete 1 ', 'delete 2 1', 'delete 0 0 0',
       'delete 0 18446744073709551616', 'set bold on 0', 'set bold maybe 0 1', 'set italic off 1 0', 'open', 'save', 'open \\x',
       'open \0', 'save a\0b', 'open /nowhere/at/all', 'show show', 'ünknown', 'save ' + 'x' * 4096,
       'save ' + 'x/' * 2000 + 'a', 'save ' + 'x/' * 1999 + 'a', 'save /', 'save /dev/null', 'save .', 'save ']


def command(rng, size):
    """Mostly sensible commands. Some ranges are outside the document."""
    kind = rng.random()
    far = size + (rng.randint(1, 5) if rng.random() < 0.08 else 0)
    a, b = rng.randint(0, far), rng.randint(0, far)
    if rng.random() < 0.95:
        a, b = min(a, b), max(a, b)
    if kind < 0.32:
        text = ''.join(rng.choice(LETTERS) for _ in range(rng.choice([0, 1, 1, 1, 2, 5, 12])))
        return f"insert {rng.choice(['plain', 'bold', 'italic', 'both'])} {a} {one_line(text)}"
    if kind < 0.42:
        return f'delete {a} {min(b, a + 6) if a <= b else b}'
    if kind < 0.64:
        return f"set {rng.choice(['bold', 'italic'])} {rng.choice(['on', 'off'])} {a} {b}"
    if kind < 0.82:
        return 'undo'
    if kind < 0.96:
        return 'redo'
    return rng.choice(ODD)


def session(seed):
    rng, model = random.Random(seed), Model()
    lines, wanted = [], []
    for _ in range(rng.choice([20, 100, 400])):
        line = command(rng, len(model.document))
        for each in (line, 'show'):
            lines.append(each)
            wanted.append(model.reply(each))
    # All the way back to the start, and all the way forward again.
    for step in ('undo', 'redo'):
        for _ in range(len(model.past if step == 'undo' else model.future) + 1):
            for each in (step, 'show'):
                lines.append(each)
                wanted.append(model.reply(each))
    run = subprocess.run([CORE], input=''.join(line + '\n' for line in lines).encode(), capture_output=True)
    got = run.stdout.decode().split('\n')[:-1]
    problems = [f'session {seed}, line {n}: {line!r}\n  core   {a!r}\n  python {b!r}'
                for n, (line, a, b) in enumerate(zip(lines, got, wanted)) if a != b]
    if run.returncode or run.stderr or len(got) != len(wanted):
        problems.append(f'session {seed}: exit {run.returncode}, {len(got)} replies to {len(wanted)} lines, {run.stderr!r}')
    return len(lines), sum(w.startswith('error') for w in wanted), problems


if __name__ == '__main__':
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 3000
    with ProcessPoolExecutor(4) as pool:
        results = list(pool.map(session, range(count), chunksize=20))
    problems = [p for _, _, each in results for p in each]
    print('\n'.join(problems[:20]))
    print(f'{count} sessions, {sum(r[0] for r in results)} commands, {sum(r[1] for r in results)} of them refused, '
          f'{len(problems)} wrong')
    sys.exit(bool(problems))
