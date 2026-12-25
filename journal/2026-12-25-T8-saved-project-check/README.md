# T8: read a project saved by the original app

F7 skipped this check: its reader had only been run against template pages. Projects saved by the original 2.0.7.0
now exist in the git-ignored `context/dumps`, so I ran the reader against them.

## What I did

- Read all nine saved projects: `s-blank`, `s-paper`, `s-photo`, `s-text`, `s-embel` (from R2), `r12-pages`,
  `r12-pic`, `r12-text` (R12), and `T7shape` (T7).
- First pass with a throwaway dump test: all nine parsed without error, but no picture had transforms.
  Cause: saved projects write `<ImageTransforms>` (and `<EraserTransforms>`), while templates write `<Transforms>`.
  `src/sbm.rs` only looked for `<Transforms>`, so it dropped the saved ones silently.
  `research/project-format.md` already said the reader must accept both.
- Fixed `src/sbm.rs`:
  - `transforms` now falls back to `ImageTransforms`.
  - Added `sbm::Image` methods `apply_eraser`, `invert_eraser`, `eraser_file`, `eraser_transforms`.
  - Unused `<EraserTransforms>` hold `BGColor="0000"` (four digits). Any all-zero BGColor in a transform now reads as
    clear (transparent). Other colours that are not eight digits are still an error.
- Page units: the `PageSizeData` doc said "inches", but `r12-pages` has page 1 at 30x20 cm (`HeightWidthUnit` 2,
  `ResolutionUnit` 1 = px/cm, 78.74) and page 2 in pixels (`HeightWidthUnit` 0). Added `PageSizeData::dpi()` and
  `to_pixels()`. The page pixel-size fallback (used when the Page has no Width/Height attributes) now uses them
  instead of `width * resolution`.
- Tests in `tests/sbm_read.rs`:
  - `reads_saved_project_pictures_and_metric_pages`: inline fixture, runs in the gate everywhere.
  - `reads_projects_saved_by_the_original_when_present`: the nine real files. Checks object counts per page, that every
    picture has `ImageTransforms` and `EraserTransforms`, that page pixel size matches its size in its units, the T7
    shape fields, `r12-pages` units, names and background alpha, and the `r12-text` texts. Files that are absent are
    skipped.

## Left as is

- Group (type 30) children are not exposed as typed objects by `sbm.rs`; they are reachable only via `Object::element`.
  `src/project.rs` (the F8 reader) handles groups.
- Captions (type 1) are `ObjectType::Other(1)` in `sbm.rs`.
- Both are out of scope for this check and were not changed.

## Not verified

- No project with an eraser actually applied was available (the R12 notes say the eraser was never saved), so
  `ApplyEraser="1"` is checked only by the inline fixture, not by a real file.
- The meaning of `BGColor="0000"` is unknown. Reading it as clear is a guess.
- Page size units other than those in the samples (0/1/2 for `HeightWidthUnit`, 0/1 for `ResolutionUnit`) are unknown;
  `to_pixels` returns `None` for them.
- No new project was saved in the original during this task; the existing dumps were enough.
