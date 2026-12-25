# R12: more saved projects from the original

## What I did
- Saved three projects with Scrapbook MAX! 2 under Wine (dumps in git-ignored `context/dumps/r12/`): `r12-text` (caption with `& < > "`, centred journal text, ribbon text), `r12-pic` (shape mask, flip, crop, rotation, group, lock, name clash, `café.jpg`), `r12-pages` (two pages, cm and pixel page sizes, background picture tiled and at 50%, Color Blend fill, shadow, outline, pin, right-aligned journal, music track).
- Wrote the findings into `research/project-format.md` and replaced its Open questions with an answered list plus a "still open, tried" list.
- Filed R15 for the gaps that are left.

## What failed or got in the way
- Another task was running the app on the same Wine prefix (`context/wine-full`), and one prefix has one wineserver, so my first windows opened on the other task's display. Fixed by copying the prefix to `context/wine-r12` and running that.
- The compositor kept tiling the private Xwayland window to a small size. Floating it and resizing it with `hyprctl` made the root big enough (see recipe.md). The root later changed size again by itself; the dialogs still fit.
- XTEST typing: `&`, `"`, `<`, `>` work with Shift on the normal keys (`>` is Shift + the `less` key). `é` could not be typed: no key code in the keymap, and a key code added at run time was ignored by Wine.
- A first page name with `<` and `>` was refused by the app ("Page names cannot contain ..."), so page 2 was named `A&B p`.

## Side effects
- `context/wine-r12` (about 1 GB copy of the prefix, git-ignored) and `context/dumps/r12/`, plus test pictures in that prefix's Documents. Nothing outside `context/`. My Xwayland and wineserver were stopped; the other task's were left alone.

## Not verified
- `é` and characters above U+00FF in typed text; `<`, `>`, `"` inside element text (journal); apostrophe.
- Eraser, invert shape, picture transparency, colour adjust, pattern fill, deleting objects and what happens to `Resources` files, a third name clash, three or more pages, a real publish run (`PublishLocations`).
- Crop offset meaning (`tx`), rotation sign from one sample, the 2.5 factor for cm-page font height: one sample each.
- Every R12 fact is from a single sample; the exe was not read again.
