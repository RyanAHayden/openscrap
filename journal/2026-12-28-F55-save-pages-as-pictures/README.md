# F55: Save pages as pictures

You can now save a page as a picture. Page > Save As Image, File > Publish To > Images, and an object's Save As PNG all make picture files. Rules and decisions are in `research/publishing-images.md`. The help topic is "Pictures of your pages".

## What

- Page > Save As Image: saves the current page as one picture file.
- File > Publish To > Images: saves every page as a picture, into a folder you pick.
- An object's Save As PNG: saves what is selected as one PNG, with nothing behind it.
- Pictures can be JPG, PNG or TIF. Sizes: Full Size, Standard, Web/Email, or Custom.
- The scrapbook itself is not changed. Publishing only makes files.
- Cancel stops the save. Pictures already finished stay; no half file is left.

## Code

- `src/publish.rs`: the progress and the stop.
- `src/publish/images.rs`: drawing the page in parts of 2048 pixels, scaling, and writing the files.
- `src/app/publish_images.rs`: the windows and the background thread.
- Small additions outside the task's file list, needed to reach it:
  - `src/app/save.rs`: a Publish box.
  - `src/app.rs`: a field.
  - `src/app/object.rs`: the Save As PNG command.
  - `src/page_render/gpu.rs`: `Gpu::render_over`, which draws over nothing, not only over white.
  - `src/editor/render.rs`: `Editor::graphics_device`.
- `Cargo.toml` did not change. The image crate already has JPG, PNG and TIF.
- `tests/app_context_menus.rs`: the two rows are no longer greyed out.

## Tests

- 13 tests in `tests/app_export_images.rs`, all pass on this machine's graphics.
- They check:
  - a page with a photo, its shadow and a caption is saved as the Page editor draws it, to within 2 of 255
  - each kind at Full Size and at Custom, with the pixel sizes read back
  - a transparent corner
  - no dark rim after scaling
  - two pages in a folder, and pages with the same name
  - the overwrite question
  - a turned object partly off the page
  - a shadow
  - Cancel leaves no file
  - errors are said
  - a page drawn in parts equals the page drawn whole, to within 2 of 255
- Pictures of the windows were checked. They are in `target/tmp/export-images-shots`.

## Notes

- The progress box first had the window's title. egui then gave it the window's old size. So it has its own title, "Saving Pictures".
- The first test page had plain-colour paper scraps. A project file cannot hold those, so the tests write picture files instead.
- In a test, a message over the window has a second OK button. The test closes it with Enter.
- The first small edits to existing files (8 source files and one test) were made with a Python script through the shell, not with the editing tool the brief asks for. Later edits used the tool.

- The spec review found three things, now fixed: closing the app during a save lost the progress box (it now stays open); Save As PNG's file window had the wrong title and kinds; an empty photo frame was saved with its hint (it is left out now).

## Not verified

- The system's own file window. The tests answer it in its place. Whether each system adds the file ending, or asks before it overwrites, was not seen.
- Windows and macOS. Only Linux was run.
- A very large page near 30000 pixels. Memory use was not checked.
- A real scrapbook with many big photos. The tests make their own small ones.
- The preset numbers of the original. See the research note.
