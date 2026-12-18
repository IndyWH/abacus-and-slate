# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Random documents through save and open, and random files through open. The core is compared with `rules.py`."""
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rules import Model, one_line, read_markdown, write_markdown

CORE = Path(__file__).resolve().parents[2] / 'bin' / 'slate-core'
LETTERS = list('ab *\\\n') + ['*', '\\', 'é', '文', '😀', '\0', '_', '#', '\U0010ffff']
NAMES = {(False, False): 'plain', (True, False): 'bold', (False, True): 'italic', (True, True): 'both'}


def run(lines):
    done = subprocess.run([CORE], input=''.join(line + '\n' for line in lines).encode(), capture_output=True)
    assert done.returncode == 0 and not done.stderr, done
    return done.stdout.decode().split('\n')[:-1]


def shown(document):
    model = Model()
    model.document = document
    return model.reply('show')


def saved_and_reopened(rng, path):
    document = []
    for _ in range(rng.choice([0, 1, 2, 5, 30])):
        marks = rng.choice(list(NAMES))
        document += [(rng.choice(LETTERS), *marks) for _ in range(rng.choice([1, 1, 2, 6]))]
    if rng.random() < 0.01:
        document *= 400
    inserts = [f'insert {NAMES[(b, i)]} {at} {one_line(c)}' for at, (c, b, i) in enumerate(document)]
    # Half of the time there is an old file, with rights of its own.
    rights = rng.choice([0o600, 0o640, 0o664, 0o755]) if rng.random() < 0.5 else None
    path.unlink(missing_ok=True)
    if rights:
        path.write_bytes(b'old')
        path.chmod(rights)
    first = run(inserts + ['show', f'save {path}', 'show'])
    content = path.read_bytes()
    kept = os.listdir(path.parent) == [path.name] and rights in (None, path.stat().st_mode & 0o777)
    second = run([f'open {path}', 'show', 'undo', 'redo'])
    wanted = shown(document)
    return (first[-3:] == [wanted, 'ok', wanted] and content == write_markdown(document) and kept
            and second == ['ok', wanted, 'error: nothing to undo', 'error: nothing to redo']), document


def any_file(rng, path):
    """Any bytes at all. An error has to leave the document and its history as they were."""
    kind = rng.random()
    size = rng.choice([0, 1, 3, 8, 40])
    if kind < 0.3:
        content = bytes(rng.randrange(256) for _ in range(size))
    elif kind < 0.9:
        content = ''.join(rng.choice(['*', '*', '**', '***', '\\', 'a', 'b ', '\n', '!', 'é', '文']) for _ in range(size)).encode()
        if rng.random() < 0.1 and content:
            at = rng.randrange(len(content))
            content = content[:at] + bytes([rng.randrange(256)]) + content[at + 1:]
    else:
        content = (b'*a*\\*\n' * 30000)[rng.randrange(6):]
    path.write_bytes(content)
    wanted = read_markdown(content)
    got = run(['insert bold 0 kept', f'open {path}', 'show', 'undo'])
    if isinstance(wanted, str):
        right = ['ok', wanted, 'document bbbb kept', 'ok']
    else:
        right = ['ok', 'ok', shown(wanted), 'error: nothing to undo']
    return got == right, content


def batch(seed):
    rng, wrong, refused = random.Random(seed), [], 0
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / 'a ☃ file.md'
        for n in range(100):
            for test in (saved_and_reopened, any_file):
                fine, what = test(rng, path)
                if not fine:
                    wrong.append(f'{test.__name__}, batch {seed}, number {n}: {str(what)[:300]}')
                if test is any_file and isinstance(read_markdown(what), str):
                    refused += 1
    return wrong, refused


if __name__ == '__main__':
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 60
    with ProcessPoolExecutor(4) as pool:
        results = list(pool.map(batch, range(count)))
    wrong = [w for each, _ in results for w in each]
    print('\n'.join(wrong[:20]))
    print(f'{count * 100} random documents saved and reopened, {count * 100} random files opened '
          f'({sum(r for _, r in results)} of them refused), {len(wrong)} wrong')
    sys.exit(bool(wrong))
