# F86a: The rest of F86 is checked and done

## What changed

- Filed as "the rest of F86". F86 landed as "part", with nothing filed for the rest.
- Why "part": the F86 session committed all its work, then ended while its test gate and spec review were still running. So `done` never ran for it. No feature was left out.
- No code changed.
- Checked F86's text against the code on main. All of it is there:
  - the two tick boxes
  - the three places
  - scrapbook marked changed
  - a test for each kind
- Ran a fresh spec review of F86's commit, ccf42d2.
- Ran the whole test suite.

## Review findings

Both are kept as F86 decided. The reasons are in research/publishing-images.md.

- Publishing again to the place the file already holds does not mark the scrapbook changed. The saved file would be the same.
- Auto-save compares only pages. A crash after publishing can lose the noted place, never pages.

## Tests

- `cargo test --workspace`: 820 passed, 0 failed, 7 ignored. The 5 in `tests/app_publish_done.rs` pass, on a GPU.
- The format and clippy checks pass.

## Not verified

- Opening the folder and PDF on Windows and macOS. Only Linux was run, in F86.
- Images and HTML were not clicked through in a real window. The tests cover them with a stand-in for the system's opener.
- Whether the original starts "Open PDF file" ticked.
- Whether the original counts a repeat publish to the same place as a change. The research is silent on both, and the original is not to be run.
