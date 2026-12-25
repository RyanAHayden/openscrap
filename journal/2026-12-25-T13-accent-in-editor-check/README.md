# T13: Run the check "Accent seen in openscrap's own editor"

Result: not possible yet. openscrap still has no editor UI to draw the accent in.

- Looked for an editor: `src/` has the model, readers and the CLI only (`main.rs`, `features.rs`,
  `gallery.rs`, `install.rs`, `model.rs`, `project.rs`, `project_model.rs`, `sbm.rs`, `template.rs`).
  `Cargo.toml` has no GUI dependency (no egui, eframe, vello, wgpu).
- Looked for a task that builds one: none in the plan (open tasks are T10, R15, T12, R16, R17, R18, R14,
  all research or checks).
- `research/gui-stack.md` (R5, T4) recommends egui + vello but says it "needs the person's pick". The
  editor can't start until that pick is made, so this check waits on it.
- `Extras::highlight` (`src/features.rs`) already gives the accent colour and badge; T6 locked its
  contrast and hue gap in tests and checked it on a mock-up over the original's screenshot. Nothing new
  to change here.
- Did not draw the accent in the `research/gui-stack/editor/` prototype: it is a throwaway spike outside
  the crate, not openscrap's editor, so it would not answer this check either, and the task is only the
  check.

Next: once the GUI stack is picked and the editor shows a page, draw one object with an extra on, take a
screenshot and compare its outline and badge with the selected-object outline beside it.

## Not verified

- The accent inside openscrap's own editor: no editor UI exists, and building one waits on the person's
  GUI stack pick (research/gui-stack.md).
