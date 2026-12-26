# Release notes for `main`

[`main.md`](main.md) lists what is new on MathCAT's `main` since the newest release candidate.
[MathCATForPython's development build](https://github.com/daisy/MathCATForPython/releases/tag/latest) shows it.

After each merge to `main`, `.github/scripts/release_notes.py` (on `main`) updates it with an AI model.
Every update is a commit on this branch, so a bad one can be undone.

## Editing by hand

You can edit `main.md` here at any time, and your changes are kept. They show up in the next build. Keep the format:

    * **Name** — text (#1234, #1235)
      * a detail

- Only use the sections `User-facing highlights`, `Speech`, `Languages`, `Navigation`, `Braille`, `Reliability` and `API`.
- The numbers are the pull requests that an item is about. When one of them is in a new release candidate, the item is removed.
  An item without numbers stays until you remove it.
- The text before the first section and the contributors are written again each time.
- The last line lists the pull requests that are done, including the ones that weren't worth mentioning.
  To have one done again, remove its number from that line and from the items. To skip one, add its number.

If a line can't be understood, the update fails with its line number, and nothing is changed.
