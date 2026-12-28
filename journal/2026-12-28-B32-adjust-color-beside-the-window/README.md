# B32: Adjust color beside the window

Adjust color made the window wait on a large photo. Large photos are now recoloured on a thread of their own. Old colours show until the new ones are ready.

## What was wrong

- Adjust color is worked out while the page is drawn, on the window's thread.
- Effects > Grayscale and Sepia use the same path.
- On a large photo, the App window stood still until the colours were done.

## Why F44's check missed it

- `tests/page_render_picture_look.rs` and the comparison with exports only compare how finished pages look.
- None of them looked at the page editor while the colours were being made.
- So a slow but right picture passed.

## Reproduced (before the fix)

- New test: `a_large_photo_keeps_its_old_colours_on_screen_until_the_new_are_worked_out`.
- It makes a 2400 x 2400 photo in the page editor, on the GPU.
- On main's code it failed: "the frame waited for the new colours: [130, 130, 130], not [220, 40, 40]".
- After the fix it passes.

## The fix

- New file `src/page_render/recolour.rs`.
- A picture of more than 256 x 256 pixels is recoloured on a thread of its own.
- Until then, the page shows the item's old colours.
- The window redraws by itself when the colours are ready.
- One job at a time per item. A dragged slider asks every frame. The latest value is worked on when the running job ends.
- At most four jobs run side by side.
- Small pictures are still done at once.
- Publish, Thumbnails and previews still wait for the right colours.
- Switching page tabs forgets the old colours.
- Hooked in by: `src/page_render/pictures.rs`, `src/page_render.rs`, `src/editor/render.rs`, and one line in `src/editor/pages.rs`.

## Spec review

- It found that on a page with too much picture, the scaled-down copy of a recoloured photo was still made on the window's thread, about half a second. Fixed: the copy is made on the same thread as the colours (`src/page_render/copies.rs`). Up to 8 copies no longer on the page are kept, so an Undo is quick too. Test: `the_scaled_down_copy_is_made_beside_the_window_too`.
- The first test checked a page picture, not the real export. It now also goes through `page_image`, which Publish To > Images uses, with a copy of the page editor's pictures.

## Second test

- `a_page_of_many_recoloured_photos_comes_to_rest`.
- It makes 40 photos with colours. That is more than the 32 kept.
- All 40 get their colours.
- Then nothing is redrawn over and over.

## Decisions

- A photo whose colours were never changed shows its plain colours first.
- A photo on a page just opened shows its plain colours first.
- When the picture file itself changes, the new picture shows plain for a moment. Example: a Mosaic Picture effect on a Sepia photo.

## Not verified

- When a page with too much picture is opened, or gets one more picture, its scaled-down copies are still made on the window's thread, as before (B29).
- When the system can start no thread, the old colours stay on the screen until the page changes again. Read, not run.
- Not tried by hand in a real window.
- Saving a scrapbook right after a change still makes its Thumbnail on the window's thread. It waits for the colours, as before. Read in the code, not timed.
- Reading a large photo from disk for the first time is still on the window's thread. Not part of this task.
- Windows and Mac not run.
