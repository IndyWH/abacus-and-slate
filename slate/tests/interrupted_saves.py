# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Stops a save part-way, in every way that can be had without special rights. The old file must never be damaged.

1. The disk takes only part of the file, and then Linux refuses (a limit on file sizes stands in for a full disk).
2. The core is killed in the middle of a write, by the same limit.
3. The core is killed at random moments.
4. If `strace` is there: the core is killed at, or Linux refuses, each system call of a save in turn.
"""
import os
import random
import resource
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

CORE = Path(__file__).resolve().parents[2] / 'bin' / 'slate-core'
OLD = b'the old file\n' * 1000
TEXT = 'some new text ' * 40000
NEW = TEXT.encode()
LIMIT = 100_000
# What a save does, in this order. The count says which of the core's calls of that name it is.
STEPS = [('stat', 1), ('openat', 1), ('fchmod', 1), ('write', 2), ('fsync', 1), ('close', 1), ('rename', 1),
         ('openat', 2), ('fsync', 2), ('close', 2)]


def start(folder, command=(), **more):
    path = folder / 'letter.md'
    path.write_bytes(OLD)
    run = subprocess.Popen([*command, CORE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, **more)
    run.stdin.write(f'insert plain 0 {TEXT}\n'.encode())
    run.stdin.flush()
    assert run.stdout.readline() == b'ok\n'
    return path, run


def finish(run):
    out, _ = run.communicate()
    return out.decode().removesuffix('\n')


def left_over(folder):
    return sorted(name for name in os.listdir(folder) if name.startswith('.slate-save-'))


def limited(ignore):
    def prepare():
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        resource.setrlimit(resource.RLIMIT_FSIZE, (LIMIT, LIMIT))
        signal.signal(signal.SIGXFSZ, signal.SIG_IGN if ignore else signal.SIG_DFL)
    return prepare


def refused_part_way(folder):
    path, run = start(folder, preexec_fn=limited(True))
    run.stdin.write(f'save {path}\nshow\n'.encode())
    reply, shown = finish(run).split('\n')
    assert reply == 'error: Linux refused, number 27', reply
    assert path.read_bytes() == OLD, 'the old file was changed'
    assert not left_over(folder), 'the temporary file is still there'
    assert shown.endswith(TEXT), 'the document was lost'
    return 'a write refused part-way: an error, and the old file is untouched'


def killed_part_way(folder):
    path, run = start(folder, preexec_fn=limited(False))
    run.stdin.write(f'save {path}\n'.encode())
    reply = finish(run)
    assert run.returncode == -signal.SIGXFSZ and not reply, (run.returncode, reply)
    assert path.read_bytes() == OLD, 'the old file was changed'
    assert left_over(folder) == ['.slate-save-a']
    part = (folder / '.slate-save-a').read_bytes()
    assert part == NEW[:LIMIT], f'{len(part)} bytes in the temporary file'
    # The part that is left over must not get in the way of the next save.
    path, run = start(folder)
    run.stdin.write(f'save {path}\n'.encode())
    assert finish(run) == 'ok' and path.read_bytes() == NEW
    return f'killed in the middle of a write, after {LIMIT} of {len(NEW)} bytes: the old file is untouched'


def killed_at_random(seed):
    rng = random.Random(seed)
    counts = {'old': 0, 'new': 0}
    with tempfile.TemporaryDirectory() as name:
        for _ in range(50):
            folder = Path(tempfile.mkdtemp(dir=name))
            path, run = start(folder)
            run.stdin.write(f'save {path}\n'.encode())
            run.stdin.flush()
            time.sleep(rng.random() * 0.004)
            run.kill()
            reply, content = finish(run), path.read_bytes()
            assert content in (OLD, NEW), 'the file is damaged'
            assert content == NEW or not reply, 'it said ok, but the old file is there'
            counts['new' if content == NEW else 'old'] += 1
    return counts


def at_step(step):
    """Kills the core at one call, or lets Linux refuse that call."""
    (call, count), way = step
    is_kill = way == 'killed'
    fault = 'signal=KILL' if is_kill else 'error=EIO'
    with tempfile.TemporaryDirectory() as name:
        folder = Path(name)
        path, run = start(folder, ['strace', '-qq', '-o', '/dev/null', '-e', f'inject={call}:{fault}:when={count}'])
        run.stdin.write(f'save {path}\n'.encode())
        reply, content = finish(run), path.read_bytes()
        assert content in (OLD, NEW), f'{step}: the file is damaged'
        is_late = STEPS.index((call, count)) > STEPS.index(('rename', 1))
        if is_kill:
            assert not reply, f'{step}: {reply}'
            assert call == 'rename' or content == (NEW if is_late else OLD), f'{step}: the wrong content'
        elif (call, count) == ('close', 2):
            assert reply == 'ok' and content == NEW, f'{step}: {reply}'
        elif is_late:
            assert reply.startswith('error: the new file is in place') and content == NEW, f'{step}: {reply}'
        else:
            assert reply == 'error: Linux refused, number 5' and content == OLD, f'{step}: {reply}'
        assert is_kill or not left_over(folder), f'{step}: the temporary file is still there'
    return step


def main():
    for test in (refused_part_way, killed_part_way):
        with tempfile.TemporaryDirectory() as folder:
            print(test(Path(folder)))
    with ProcessPoolExecutor(4) as pool:
        counts = list(pool.map(killed_at_random, range(20)))
        old, new = (sum(count[which] for count in counts) for which in ('old', 'new'))
        print(f'killed at {old + new} random moments: {old} times the whole old file, {new} times the whole new one, '
              'never anything else')
        if shutil.which('strace'):
            steps = list(pool.map(at_step, [(step, way) for step in STEPS for way in ('killed', 'refused')]))
            print(f'killed at, or refused, each of the {len(STEPS)} calls of a save ({len(steps)} runs): all right')
        else:
            print('strace is not there, so the calls were not stopped one by one')


if __name__ == '__main__':
    sys.exit(main())
