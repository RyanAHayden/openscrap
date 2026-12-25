# F11: Page renderer on vello, real photos and papers in the page editor

Result: done. `cargo test --test page_render` passes (13 tests). `cargo test --workspace` passes.

- New `src/page_render.rs`:
  - `Images` finds each picture on disk and decodes it once (cached). A source not found before is looked up
    again when a folder is added.
  - Relative paths, as the project file keeps them (`AutoPlay\Images\x.jpg`, backslashes read as separators),
    are looked up in this order:
    1. the project's Resources folder (where the original copies every picture, `research/project-format.md`),
    2. the project folder,
    3. the user's install (added by `editor::run` via `install::find_user_install`).
  - Absolute paths are used as they are.
  - An empty photo frame (a template slot with no file) names no picture, so it is not reported as missing.
  - PNG and JPEG via the `image` crate. Pictures longer than 4096 px (`MAX_SIDE`) are scaled down on reading,
    to stay within GPU image limits.
- `scene(page, images, pixels_per_inch)` builds a vello Scene:
  - Background: a colour, or a picture stretched to the page.
  - Then papers, photos and embellishments, bottom first, each turned with its item.
  - A picture not found is drawn in the warm placeholder colour (214, 200, 176).
  - Text is left out. The editor still draws text with egui on top of the texture.
- Gpu (vello `Renderer` on a wgpu device):
  - `Gpu::new` shares egui's device. `research/gui-stack.md` found both use wgpu 30.
  - `Gpu::headless` uses its own device, for tests and later export.
  - `texture` is Rgba8Unorm. An sRGB view would darken the page, per `research/gui-stack.md`.
  - `render` and `read_back`. `render_page` gives the page as an image.
- Editor (`src/editor.rs`):
  - `attach_gpu(egui RenderState)` registers the page texture with egui's renderer.
  - The page is rendered again only when the page or its pixel size changed. One texture pixel per screen pixel.
  - `editor::run` attaches eframe's wgpu render state on the first frame, and prints why if it cannot.
  - Without a GPU (tests with no renderer) the old stand-ins are drawn.
  - A picture not found keeps its file-name label.
- Cargo.toml: `vello` 0.12 and `pollster` 0.4 added.
- `src/lib.rs`: one line, `pub mod page_render`, outside the task's file list. It was needed to add the module.
- Tests `tests/page_render.rs`:
  - Pictures found in Resources. Found after a folder is added. A broken file counts as missing. The missing list.
  - A 4x3 inch page with a 100x50 photo at 50 px per inch, rendered headless and compared pixel by pixel with
    the source file: worst difference 0, mean 0.000.
  - The photo turned 180 degrees matches the source upside down.
  - A half-transparent embellishment shows the mat under it. A missing photo shows the placeholder.
  - An image paper, and a background.
  - The editor itself through egui_kittest's wgpu renderer with `attach_gpu`: the photo on screen matches the
    source (mean 0.000, worst 0).
  - Against the original (R3's dump `context/dumps/r3/crafty`, git-ignored, with its Resources and the original's
    `_pgImage_N.jpg` page images): page 1 rendered at the page image's size (136x136) has mean difference
    13.06 of 255 against `_pgImage_0.jpg`. The test asserts mean < 20 and runs only where the dump is.
  - The editor on the same template: every picture found, five page tabs. Screenshot looked at:
    `target/tmp/page-render-shots/editor-crafty.png` (not in git, as it holds the original's content).
- Compared with the original, crafty page 1: same papers, embellishments, cup, ribbon and oval. The differences
  are text (drawn by the editor, not the renderer) and the empty photo frames. The original draws them as grey
  frames with "Double click to select a photo". openscrap draws the warm placeholder.
- What failed first:
  - wgpu 30 API names differed from the prototype: `InstanceDescriptor::new_without_display_handle_from_env`,
    `RequestAdapterOptions::default`, and `get_mapped_range` returns a Result.
  - A test saved an RGBA image as JPEG. JPEG has no alpha, so it is now saved as RGB.
  - The template's empty photo frames were listed as missing pictures. Empty names are now skipped.
- After the spec review:
  - The page texture is drawn again when a picture folder is added (`Images::generation`), not only when the
    page or its size changes.
  - Tests for a paper found in an install folder (after the project's own copy) and for empty photo frames.
- The real window: `openscrap --editor` on the crafty template, on this desktop's Wayland session for 8 seconds
  (closed by `timeout`). The window mapped and the page renderer attached with no error printed. It opened on
  a workspace that was not on screen, so it was then run inside a headless sway (`WLR_BACKENDS=headless sway`
  with a config that starts the editor, its own `XDG_RUNTIME_DIR` in the session scratchpad) and screenshot
  with `grim`. Looked at: the template's papers, embellishments, cup and oval drawn by the page renderer in the
  real eframe window, five page tabs above. The picture is not kept in git (it holds the original's content).
- Follow-ups filed: F17 (text through vello, in layer order, wrapped) and F16 (empty photo frames drawn as the
  original draws them).

## Not verified

- Text through vello: not done. Text is still drawn by egui above all pictures, whatever its layer. Long journal
  text is not wrapped, as before this task. Filed as F17.
- Empty photo frames' look (grey with prompt text in the original): not done. Filed as F16.
- Shape masks (ApplyShape, ShapeFile), crops, shadows, outlines, and alpha and tiling of papers: the page model
  does not hold them yet (kept aside by `project_model`), so they are not drawn.
- Picture quality setting (the original's Display Quality: bilinear zoomed out, lanczos zoomed in): vello's
  medium (bilinear) quality is used for all pictures.
- Other machines: a machine with no GPU and no software Vulkan shows the stand-ins. Tested only on this
  machine (radv), and on HiDPI only through the code (one texture pixel per screen pixel), not on a HiDPI
  screen.
- Pictures from the user's install named by template or Gallery paths: the install root is added as a lookup
  folder, but no project naming an install picture was tried.
