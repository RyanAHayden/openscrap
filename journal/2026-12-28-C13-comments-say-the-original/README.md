# C13: code comments say "the original"

- Reworded the comments that named the original program in `src/features.rs`, `src/lib.rs`,
  `src/template.rs`, `src/project.rs` and `src/sbm.rs`. Comments only.
- `git grep -i 'scrapbook max' src` now shows three lines:
  - `src/app/open.rs`: the folder name under Documents (a string).
  - `src/project.rs`: the `IRProductName` value written to files (a string).
  - `src/page_render/fonts.rs`: a comment giving the real install path. Kept, as the task says to keep paths.

## Not verified

none
