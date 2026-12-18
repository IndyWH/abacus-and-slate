PASS. Slate now saves safely, both apps are in one repo, and both proofs check from scratch. Nothing was admitted and no axioms were added.

Run on 18 December 2026.

## Open the apps

```
~/Projects/abacus-and-slate/bin/abacus
~/Projects/abacus-and-slate/bin/slate
```

## What changed

**Safe save in Slate**

1. Slate looks at the old file.
2. It makes a new, hidden file in the same folder, called `.slate-save-a`. If that name is taken, it tries `b`, and so on.
3. It gives the new file the old one's permissions, writes the whole document to it, and waits until Linux says it is on the disk.
4. Only then does it swap the new file in, in one step. After that it flushes the folder too.
5. If any of steps 1 to 3 fails, or the swap itself, it removes the hidden file and shows an error. The old file is untouched.

**One repo**

- `abacus` is the calculator and `slate` is the word processor. The windows and programs have the new names.
- `build.sh` builds both and checks both proofs again from scratch. It takes about two and a half minutes.
- `checks.sh` runs the tests. `checks.sh all` also plants the mistakes.
- `LICENSE`, `NOTICE`, the `LICENSES` folder and `README.md` are new.

## What the save proof covers

Three claims are new, in `slate/core/specs/Claims.antt`. They hold for every run, at every moment.

- **Claim 8.** The program never writes to the old file. It writes only to a temporary file that it made itself. It swaps that file in only if the bytes written are exactly the saved document, and Linux has said they are on the disk. It only ever removes its own temporary file.
- **Claim 9.** The reply is true. `ok` means the whole new document is in place and on the disk. An error means nothing was swapped in. There is one other case, below.
- **Claim 10.** The temporary file is in the same folder as the old one.

The round-trip proof and the other old claims are unchanged.

The other case: the swap worked, but Linux could not confirm that the folder was flushed. Slate then says that the file has the new text, but may not be safely on the disk.

**No system call was missing.** Rattle's library has all of them, so the core does the whole save.

**What is still not proved:**

- That Linux and the disk do what they say. The proof is about the requests and the answers, not about the disk itself.
- The window. It shows the error, and it follows links so that a link is not replaced by a file. Both are tested, not proved.

## Checks

| Check | Result |
|---|---|
| Both proofs, from scratch | passed |
| Abacus: nine set lines | 9 right |
| Abacus: random lines against a Python version | 60,009 lines, 0 wrong |
| Abacus: window tests | 7 passed |
| Abacus: mistakes planted in the code | 11 of 11 refused by the proof |
| Slate: random edits against a Python version | 20,000 sessions, 13.6 million commands, 0 wrong |
| Slate: random files saved and opened | 40,000, 0 wrong |
| Slate: window tests | 14 passed, one of them new |
| Slate: mistakes planted in the code | 27 of 27 refused by the proof, 10 of them new, about saving |
| **New:** saves interrupted part-way | passed |
| Both real windows | opened, no errors |

The interrupted-save test does four things:

- It makes Linux refuse a write part-way. The old file was untouched, and there was an error.
- It kills the core in the middle of a write. The old file was untouched.
- It kills the core at 1,000 random moments. The file was always the whole old one or the whole new one.
- It kills the core at each of the 10 steps of a save, and makes Linux refuse each one. All 20 runs were right.

The same test fails at once on the old version of the word processor, so it does notice a damaged file.

It does not cut the power. That was not tested.

**About the planted mistakes.** On the first run, 7 of the new ones were refused only because a name in the proof had gone missing. That says little. I rewrote those 7 so that only the behaviour is wrong, and ran all 27 again. The table has the second run.

## Name search

I searched public GitHub repos with `gh`. I changed nothing because of it.

**abacus-and-slate:** no repo has this name.

**Abacus: these could be confused with ours**

- `viktordanov/abacus`: a calculator for the terminal. The closest match. Last changed in 2022.
- `aryan68125/Abacus-calci`, `archx3/Abacus-Calc` and `studTon/abacus_calc`: small calculator apps.
- About ten more tiny repos are called "abacus calculator" or similar. Most look like exercises.

**Abacus: same name, different thing**

- `victorbalssa/abacus`: a money app for phones, in the App Store.
- `kiesraad/abacus`: Dutch election software.
- `narrowtux/abacus`: a library that works out sums.
- `empero-org/abacus` and `abacus-desktop`: an AI coding tool.
- `abacusai/abacusai-desktop`: the desktop app of the company Abacus.AI.
- `abacusmodeling/abacus-develop`: physics software.

**Slate: these could be confused with ours**

- `ianstormtaylor/slate`: a very well-known toolkit for building text editors, with over 31,000 stars. The biggest risk of confusion.
- `Srbh07/Slate_Text_Editor`: a small text editor called Slate.
- `Madhu-U/Slate-Notes` and `Dylan-Ambrose/slate-notes-downloads`: note-taking apps.
- Many small "slate text editor" repos. Most are built with the toolkit above.

**Slate: same name, different thing**

- `slatedocs/slate`: makes web pages for documentation. Also very well known.
- `mitchcurtis/slate`: a pixel art editor for the desktop.
- `jigish/slate`: a window manager for Mac.

I searched GitHub only, not app stores or trade marks.

## Good to know

- **The git history is fresh.** The old commits have your home folder and an email address in them, so I did not carry them over.
- **The commit uses a GitHub no-reply address.** It has your GitHub user name in it, but not your real email.
- **The old projects are as they were.** I made the safe save in the new repo, so `rattle-editor` still has the old way of saving. Use the new Slate from now on.
- **Read-only files are now refused.** Slate shows an error instead of replacing them.
- **A killed save can leave a small hidden file,** such as `.slate-save-a`. It is safe to delete.
- **Permissions are kept, but not everything.** A different owner, or a second name (hard link) for the same file, is not.
- **`bin` and `logs` are not in git.** They stay on this computer.
- **Nothing was pushed, and there is no remote.** Nothing needed sudo.
