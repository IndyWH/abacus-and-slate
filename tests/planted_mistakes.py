# Copyright 2026 Herath M W I Herath. SPDX-License-Identifier: AGPL-3.0-or-later
"""Puts one mistake in each of several copies of a program, and builds them all. The proof has to refuse each one.

Run it with `abacus` or `slate`, and perhaps the names of some mistakes. The mistakes are in tests/mistakes.py of each.
An untouched copy is built with them, and that one has to pass.
"""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RATTLE = Path(os.environ.get('RATTLE') or REPO.parent / 'rattle' / 'rattle').resolve()
APP = sys.argv[1] if len(sys.argv) > 1 else 'slate'
CORE, TARGET = {'abacus': (REPO / 'abacus' / 'engine', 'engine'), 'slate': (REPO / 'slate' / 'core', 'editor_core')}[APP]
sys.path.insert(0, str(REPO / APP / 'tests'))
from mistakes import MISTAKES

# More words choose some of the mistakes.
if sys.argv[2:]:
    MISTAKES = {name: MISTAKES[name] for name in ['untouched', *sys.argv[2:]]}

# A refusal for one of these reasons would say that the copy is badly made, and not that the mistake was seen.
SHALLOW = ('is not in scope', 'has no field', 'no field `', 'level argument', 'expected', 'could not be loaded', 'missing field', 'that can be named from here')


def main():
    folder = Path(tempfile.mkdtemp(prefix='planted-'))
    for name in ('.bazelrc', '.bazelversion', 'MODULE.bazel', 'MODULE.bazel.lock'):
        shutil.copy(CORE / name, folder)
    module = folder / 'MODULE.bazel'
    module.write_text(module.read_text().replace('../../../rattle/rattle', str(RATTLE)))
    (folder / 'BUILD.bazel').write_text('')
    for name, changes in MISTAKES.items():
        copy = folder / name
        copy.mkdir()
        shutil.copy(CORE / 'BUILD.bazel', copy)
        for part in ('src', 'specs', 'proofs'):
            shutil.copytree(CORE / part, copy / part)
        for file, old, new in changes:
            text = (copy / file).read_text()
            assert text.count(old) == 1 or file.startswith('proofs/') and old in text, f'{name}: found {text.count(old)} times in {file}: {old}'
            (copy / file).write_text(text.replace(old, new))

    subprocess.run(['bazel', 'build', '--keep_going', '--jobs=14', '//...'], cwd=folder,
                   stdout=sys.stdout, stderr=subprocess.STDOUT)
    print('\n==== Summary')
    wrong = 0
    for name in MISTAKES:
        # Alone, so that the exit code is about this copy only. Bazel remembers what passed.
        run = subprocess.run(['bazel', 'build', f'//{name}:{TARGET}'], cwd=folder, capture_output=True, text=True)
        passed = run.returncode == 0
        first = next((line for line in run.stderr.split('\n') if line.startswith('error:')), '')
        is_shallow = any(reason in first for reason in SHALLOW) and 'expected type' not in first and '(expected)' not in first
        right = passed == (name == 'untouched') and not is_shallow
        wrong += not right
        print(f"{'ok   ' if right else 'WRONG'} {name}: {'proved' if passed else 'refused, ' + first[:150]}")
    subprocess.run(['bazel', 'shutdown'], cwd=folder, capture_output=True)
    shutil.rmtree(folder)
    print(f'{len(MISTAKES) - 1} planted mistakes, {wrong} wrong')
    sys.exit(bool(wrong))


if __name__ == '__main__':
    main()
