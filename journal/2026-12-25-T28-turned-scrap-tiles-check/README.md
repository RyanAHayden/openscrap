# T28: paper scrap tiles on a turned scrap, compared with the original

B3 skipped this check. It compares the tiles on a paper scrap with the original's tiles, on a turned scrap.
I ran it live, side by side with the original, using the same session as T31.

## What I did
- Used the same session and projects as T31 (see that entry).
  - `t28-check`: `brick-001.jpg` (100x100) on a 500x500 page-pixel scrap, turned 30 degrees clockwise.
  - `t28-extra`: a flipped 600x450 scrap under `photoshape-arrow23`.

## What I found
- The original tiles a turned scrap from its own corner. The tiles turn with the scrap, as B3 guessed.
- A flipped scrap mirrors its tiles inside its own frame. F26 left this unverified.
- The shape is not mirrored.

## What I changed
- No code change. Our code already matched the original.
- `tests/page_render_tiles.rs`: new test `turned_and_flipped_paper_scraps_tile_as_in_the_original`. It renders both
  projects at 64% and compares them with the original's page crops.
  - Mean colour difference: 2.3 out of 255 (turned) and 2.7 (flipped).
  - For contrast, with our tiles moved half a brick (32 screen pixels), the difference is 50.3 (turned) and 31.7
    (flipped).
  - The test is skipped where the context files are missing.
- Looked at a side-by-side picture by eye. Same bricks, same phase.

## Not verified
- Real Windows. Only Wine was used.
- Pages at other than 200 dpi.
- PatternScaleX and PatternScaleY other than 1.
- Turn angles other than 30 degrees.
- Only one zoom (64%) was compared. Tile placement at full size, to the sub-pixel, is not checked.
