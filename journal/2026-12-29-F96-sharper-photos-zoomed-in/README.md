# F96: sharper photos when zoomed in

Asked: zoomed in on a page with many large photos, photos out of view still counted against the graphics card's room. So photos in view were drawn from smaller copies than needed.

## Shown first

- Test: tests/editor_zoomed_pictures.rs. 12 photos of 3000 x 2000, window 900 x 700, zoom 250 %.
- On main's code, before the change: 2 of 3 tests failed.
  - A photo in view was up to 41 of 255 colour levels off from the page with that photo alone.
- The third test checks a shadow whose photo is out of view. It passes on main too. It guards the new code.
- After the change: at most 1 level off, and all 3 tests pass.

## Change

- A picture out of view is left out of the page's scene for the screen. Its masks and its shadow go too.
  - Code: src/page_render/in_view.rs (new).
- Each picture is checked by where it lies on the page.
- A shadow is checked by its own place.
- A text filled with a picture is checked by its letters.
- The scene is made again when scrolling brings a picture into view or takes one out.
- Otherwise scrolling uses the same scene as before.
- Exports, prints and thumbnails have no view. They draw all of the page, as before.
- Pictures out of view are still read when the page opens and keep their halves. They are ready when scrolled to.
- When even the pictures in view do not fit, they are still drawn from scaled-down copies, as before.

## Decisions

- Only what is in view counts. No margin round it.
- A margin would take room from the photos seen.

## Not verified

- Not seen on a real screen. The page is read back from its texture.
- Only this machine's AMD card. No Windows or Mac.
- The time of a scroll that brings many photos in is not measured for this task alone.
  - Scrolling zoomed in could make copies or a new renderer on the App window's thread. Found in review.
  - It is fixed on the same branch by B46's mechanism: Scroll at 300% slowest 7.7 to 9.3 ms.
