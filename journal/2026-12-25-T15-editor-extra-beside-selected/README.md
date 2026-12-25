# T15: Pick the GUI stack, build the editor, screenshot an extra beside a selected object

Result: egui picked for the app shell. A first editor slice runs with `openscrap --editor`. Screenshot
shows an extra's accent beside the selected object's outline.

- Picked the GUI stack: egui (eframe 0.38, wgpu) for the app shell, as `research/gui-stack.md` recommends.
  - Decided without asking: the task says to pick, and the research recommends egui after T4's end-to-end
    prototype.
  - The canvas is drawn with egui's own painter for now. This is the start path `research/gui-stack.md`
    names as the fallback ("the editor can start on it without vello and swap the renderer behind the
    page-render module later").
  - vello comes when the page renderer loads real images.
  - This keeps the dependency tree smaller for now.
- Built a first slice of the page editor in `src/editor.rs` (`Editor`).
  - Shows a `Page` on the original's grey stage (220,220,220).
  - Draws papers, photo and embellishment placeholders (warm tone, with the file name; images not loaded
    yet), and text (turned with the item).
  - Click selects the topmost item by its turned frame. A click on bare paper deselects. Drag moves the item.
  - `Editor::outlines()` works out what is drawn round items, apart from drawing:
    - The selected item gets the original's selected-object outline (152,176,192) with white corner handles.
    - An item that uses an extra (`Editor::mark_uses`) gets `Extras::highlight`: accent #b824b0 outline and an
      "Extra" badge at its top-right corner. This shows only while the extra is on.
- `openscrap --editor` opens the editor in a window on a sample page (`Editor::sample`):
  - a 12x12 page, a mat, a photo "beach.jpg" that uses remove-background, a selected photo "picnic.jpg"
    beside it, and a title.
  - Extras come from the user's settings file and `OPENSCRAP_FEATURES`.
- Tests in `tests/editor.rs`:
  - Corners and hit-testing of turned items.
  - Click selection.
  - The outline list with the extra on and off.
  - A drag through egui_kittest (no renderer, so it runs anywhere).
  - A headless screenshot through egui_kittest's wgpu renderer. It checks:
    - the stage grey;
    - more than 300 exact accent pixels round the marked photo;
    - more than 300 exact selected-outline pixels round the selected one;
    - no accent on the selected photo or anywhere else;
    - with the extra turned off, no accent at all and the same selected outline.
  - It saves `target/tmp/editor-shots/extra-beside-selected.png` and `extra-off.png`.
- What failed first:
  - The drag moved 0.75 inch instead of 1. egui starts a drag only after the pointer moves a little. Fixed by
    grabbing at the press point.
  - One wgpu RenderState can serve only one egui_kittest harness. The test renders twice from one harness and
    turns the extra off between.
- Ran the real window: `OPENSCRAP_FEATURES=remove-background openscrap --editor` inside a private headless
  sway (`research/gui-stack/vpointer/sway-headless.conf`), screenshot with grim.
  - It shows the same as the test: magenta outline and badge on beach.jpg, blue-grey outline and handles on
    picnic.jpg. The two are easy to tell apart.
  - Screenshots (git-ignored) in `context/screenshots/T15/`: `window-extra-beside-selected.png`,
    `extra-beside-selected.png`, `extra-off.png`.
- Changed the photo placeholder from blue-grey to a warm tone after the first screenshot. The blue-grey was too
  close to the selected outline.
- Next:
  - load the real images (photos, papers, embellishments) through a page renderer (vello, per research);
  - resize and rotate handles;
  - undo;
  - opening a project file.

## Not verified

- The accent beside the original's own selected object in the original app. The comparison here is openscrap's
  editor drawing the original's selected-outline colour (from `research/ui-colours.md`), not the original itself
  side by side.
- The screenshot test on GitHub CI's Ubuntu runner: not seen yet, as CI runs after the push. CI now installs
  software Vulkan (mesa-vulkan-drivers) and sets `OPENSCRAP_REQUIRE_GPU=1`, so the test must run there, not
  skip. The same test binary passed on software Vulkan (lavapipe) in a throwaway Arch container, and on the AMD
  GPU (Mesa radv) here. Elsewhere, with no GPU and no software Vulkan, it prints "skipped: no wgpu adapter".
- The window with a physical mouse, HiDPI scale above 1, X11 and Windows. Only run in headless sway at scale 1;
  nobody used it live.
- Whether the original draws handles at the corners only or at edge midpoints too. Handles here are at the four
  corners.
