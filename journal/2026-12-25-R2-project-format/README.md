# R2: project file format

## What I did
- Ran the original under Wine on a private Xwayland (recipe in `research/install-layout.md`) and saved five projects: blank, paper (brick-001), photo (a 300x200 JPEG), caption "Hello", embellishment (Crafty Charm 012). Each added one thing to the last, so neighbouring diffs show that one thing. Saved the embellishment once more after a drag to see how a move is stored.
- Diffed them and wrote `research/project-format.md` (container, byte account of the blank file, every element and attribute, units, coordinates, references).
- Imported the exe into Ghidra (headless) and read the Object attribute writer, the object constructors (type ids 1, 2, 6, 30) and the ProductID check.

## What failed
- First Ghidra run failed: the project path started with `.cache` ("Path element starting with '.' is not permitted"). Moved the Ghidra project under `context/dumps/r2/`.
- Journal text dialog: its OK button was off screen (the Wine window outgrew the 1181x643 Xwayland root), so no journal or ribbon sample was saved. Used the Crafty Charm template for those.
- The decompile has no function names (MFC, stripped), so reading the full loader was not practical.

## Side effects
- Added projects `s-blank`, `s-paper`, `s-photo`, `s-text`, `s-embel` and `Documents\test-photo.jpg` to the Wine prefix in `context/wine-full` (git-ignored). Nothing outside `context/`.

## Not verified
- See the "Not verified" section of `research/project-format.md`: journal/ribbon/group saved by the app, text escaping and non-ASCII, name clashes, multiple pages, most enum values, the full loader.
