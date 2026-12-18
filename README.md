# Abacus and Slate

Two small desktop apps for Linux.

- **Abacus** is a calculator for whole numbers.
- **Slate** is a word processor for plain text with bold and italic. It saves Markdown files.

Each app has two programs. One does the real work: the arithmetic engine in Abacus, and the document core in Slate. The other is the window that you see.

The engine and the core are **proved**. They are written in Rattle, and their proofs are checked by AnTT, a proof assistant. The windows are written in Rust. They are **tested, not proved**.

## What is proved

A proof here covers every possible input, not just the ones that were tested.

### Abacus

- The answer is the right one by the written rules. Brackets come first, then `*`, `/` and `rem`, then `+` and `-`.
- Division rounds towards zero, so `-7 / 2` is `-3`.
- No answer is ever silently wrong because a number is too big. You get `Error: too large` instead. The limits are those of a signed 64-bit number, about 9 million million million either way.
- Dividing by zero gives `Error: divide by zero`. A line that makes no sense gives `Error: cannot read`.
- The engine reads one line and prints one line. It never crashes because of what you type.

### Slate

- Inserting, deleting, bold and italic change exactly what they should, and nothing else.
- Undo takes back each edit exactly, one by one. Redo puts each one back.
- If you save a document and open it again, you get the same document back.
- Opening any file gives a document or an error. An error leaves your document as it was.
- A save never writes to your old file. It writes a new, temporary file in the same folder. The bytes written there are exactly the saved document.
- The new file takes the old one's place only after all of it was written and Linux said it was safely on the disk. This happens in one step.
- If anything fails before that step, the old file is not touched, and the core reports an error.

## What is trusted

A proof is only as good as what it stands on. These parts are not proved here:

- **The windows.** They could show something wrong, or send the wrong thing to the engine or the core.
- **The written rules.** They are in the `specs` folders. If a rule does not say what people want, the proof does not help.
- **Rattle and its checker, AnTT.** A mistake in them could let a wrong proof through.
- **Rattle's model of the processor and of Linux.** The proofs are about which requests are made to Linux, and what Linux answers. They trust Linux and the disk to do what they say. That includes swapping a file in one step, and keeping flushed data through a power cut.

A proved program can still stop if the computer runs out of memory.

## Please note

- Rattle is Anthropic's research preview. It is not maintained, and it has not been security audited.
- This project has not been security audited either. Keep backups of files that matter.
- This project is not made or endorsed by Anthropic.

## How to build

You need Linux on an x86-64 computer. The processor must support x86-64-v3, as most do since about 2015. Nothing else is supported.

1. Build Rattle first, from [github.com/anthropics/rattle](https://github.com/anthropics/rattle). Follow "Building from source" in its `rattle/README.md`. This takes hours.
2. Put this folder beside the Rattle folder, so that the two are neighbours.
3. Run this here:

```
./build.sh
```

It builds both apps and checks all the proofs again from scratch. It stops with an error if any proof fails. This takes a few minutes. `./build.sh quick` skips proofs that have not changed.

If Rattle is somewhere else, say where its inner `rattle` folder is:

```
RATTLE=/path/to/rattle/rattle ./build.sh
```

Then open the apps:

```
bin/abacus
bin/slate
```

Keep the files in `bin` together. Each window looks for its other program beside itself.

## How to test

```
./checks.sh
```

This takes about a minute. It needs Python 3. One test kills a save part-way, many times, and checks that the old file is never damaged. It tests more if `strace` is installed.

`./checks.sh all` also puts mistakes into copies of the code on purpose. The proofs must refuse every one.

## What is where

| Folder | What it has |
|---|---|
| `abacus/engine`, `slate/core` | The proved programs: code in `src`, rules in `specs`, proofs in `proofs` |
| `abacus/window`, `slate/window` | The windows |
| `abacus/tests`, `slate/tests`, `tests` | The tests |

To see what is claimed, start with `abacus/engine/specs/Lib.antt` and `slate/core/specs/Claims.antt`.

## Good to know about saving in Slate

- A save keeps the old file's permissions. It does not keep other things, such as a different owner or a second name (a hard link) for the same file.
- Slate will not replace a read-only file. It shows an error.
- If Slate is killed during a save, it can leave a small hidden file behind, named `.slate-save-a` or similar. It is safe to delete.

## Licence

Copyright 2026 Herath M W I Herath. The licence is AGPL-3.0-or-later. See [LICENSE](LICENSE).

Both proved programs have parts of Rattle built into them. Rattle is copyright 2026 Anthropic PBC, under the Apache License 2.0. See [NOTICE](NOTICE) for which parts these are, and for the other licences.

Built by a GP with Claude.
