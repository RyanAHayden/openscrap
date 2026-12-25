# T19: new captions and ribbon text still cannot be made

Task T19: second try at the check T16 could not run. It compares new captions and ribbon text with the original's own. Still nothing to compare.

## What I did

- Checked the code again. `ItemKind` in `src/model.rs` still has only Photo, Paper, Embellishment and Text. `new_object` in `src/project_model.rs` still saves every new text as journal text (type 2).
- Checked the plan. No open task added making captions (type 1) or ribbon text (type 6), so a third retry would find the same.
- Filed F15: make new captions and ribbon text. Its check is this comparison, against one of each added in the original's own UI under Wine.
- Research note `research/project-writer.md`, "Not verified": the line now names F15.

## Result

- Not possible now. The check moves to F15.

## Not verified

- New caption and ribbon text defaults against the original's: openscrap cannot make either yet (F15 adds them).
- Did not drive the original under Wine to record its own new-caption defaults: with no openscrap output to compare, F15 does that beside its code.
