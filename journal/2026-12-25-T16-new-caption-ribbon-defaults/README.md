# T16: new captions and ribbon text cannot be made yet

Task T16: ran the check F10 skipped. It compares new captions and ribbon text with the original's own. There is nothing to compare, so no code changed.

## What I did

- Checked the code.
  - `ItemKind` in `src/model.rs` has Photo, Paper, Embellishment and Text only.
  - `new_object` in `src/project_model.rs` writes every new Text item as a JournalText object (type 2).
  - No code path makes a new Caption (type 1) or RibbonText (type 6). No task in the plan adds one.
- Existing captions and ribbon text read from a file keep their own objects. They are edited in place. Tests `text_edits_save_into_the_caption` and `edits_save_as_the_original_saves_them_again_when_present` already cover this.
- Did not run the original under Wine. openscrap has no output to compare it against.

## Result

- Not possible now. Nothing to compare.
- Research note `research/project-writer.md`, "Not verified": the line now says so and when to compare.

## Not verified

- New caption and ribbon text defaults against the original's: openscrap cannot make either yet.
