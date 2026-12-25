# F8: project file reader and writer

## What I did
- Added `src/project.rs`: `project::Document` with parse (ISO-8859-1 bytes or a string), read, write, to_bytes, to_xml and new_blank.
- The model is in page pixels and corner points. It is not the inch-based model in `src/model.rs`. Converting between them is not done.
- Typed: Page, and objects of type 1 (caption), 2 (journal text), 3 (picture), 6 (ribbon text) and 30 (group).
- Unknown object types and unknown child elements are kept as plain elements and written back.
- Colours stay as hex text, because the app writes `BGColor="0000"` (4 digits).
- Added `tests/project_format.rs` and six hand-written fixtures in `tests/fixtures/project/` (blank, paper, photo, text, embel, template). Their CRLF line ends are kept by a `.gitattributes` there.
- Each fixture parses, writes back byte for byte, and parses to the same model.
- `Document::new_blank` writes exactly the blank fixture.
- `template.sbm` uses the older template spellings, a nested group and a made-up type 99.
- Added the tests that need git-ignored files. They print "skipped" when the files are missing:
  - the five R2 samples in `context/dumps/r2`,
  - the three shipped templates,
  - three R12 projects copied to `context/dumps/f8/` (r12-text, r12-pic, r12-pages).
- Wrote `research/project-writer.md` with the number, escaping and group findings.
- Commits: `a87baf6` (reader and writer, samples), `6d11e0e` (typed groups, older spellings, checks against R12 and group samples).

## What failed
- Wine under a private Xwayland with the shared prefix `context/wine-full` died at once: "X Error BadWindow (X_UnmapWindow)". Another session (R12) was using the same prefix's wineserver on a different display.
- Worked around it by copying the prefix with `cp --reflink` to my scratchpad. The app ran.
- The Journal Text dialog opened partly off screen to the right again. The Xwayland root stayed 1181 px wide whatever `-geometry` I asked for.
- Then I found that R12 had just saved journal text, ribbon text and a group from the app. I used those files instead of saving my own.

## Side effects
- The app's New dialog created an empty project folder `f8text` in `Documents/Scrapbook MAX! 2.0/Projects`. Wine maps Documents to the real home Documents. The R2 and R12 projects are there too. Left in place.
- Copied R12's three `.sbm` files to `context/dumps/f8/` (git-ignored).

## Not verified
- The writer's choices for newlines and tabs in attributes (`&#10;`, `&#13;`, `&#9;`) were not checked against the app.
- Newlines in journal text (written as CRLF) were not checked against the app.
- Characters above U+00FF (written as `&#N;`) were not checked against the app. R12's "café" came out as "caf", so non-ASCII typing did not reach the app.
- My own journal, ribbon and group save from the app was not done. I used R12's files.
- The model was not compared with what the app shows on screen.
- The meaning of `Align` 0.5 and 1, and of the 4-digit `BGColor`, is not known.
- Not known whether the app accepts a file written with 17-digit numbers. That only happens for values the app would not write itself.
