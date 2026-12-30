# T83: a stretched shadow, dragged with the mouse

## Answer

Not quite. The shadow is clean during the drag, but too wide, and it jumps once the mouse is held still.

- During the drag the shadow is smooth and in place. It follows the photo. There are no gaps, blocks or stripes.
- The blur is stretched with the photo. At twice the size it is about twice as wide as it should be. It shows past the top and left edges.
- It snaps to the right shadow in one frame, about 0.2 s after the mouse stops. The button is still down.
- The jump is easy to see at the strongest blur. It is milder at half that blur.
- This is my own judgement from the pictures.

Follow-up: B77. No product code changed.

## Follow-up

- B77 is filed, low priority. It covers keeping the blur width during the drag.
- It names the files, and the check: a 50 pixel blur at 200 per inch, dragged to twice its size.

## How it was run

- Release build of this branch, main at a262298.
- AMD Radeon 8060S.
- `openscrap --editor <page>.sbm` in a private headless sway.
- Screen 1920 x 1200 at 60 Hz. Own settings folder.
- Page at Fit All (90 %).
- Virtual mouse: the vpointer build from T82.
- The drag was 45 moves in about 1.4 s, so about 30 ms per move.
- Mouse held still for 1.2 s, then let go.
- grim took a picture about every 16 to 35 ms all through. Each was compared with the last.

## The page

- 8 x 6 in at 200 per inch, white.
- One photo, 2.4 x 1.8 in.
- Dragged by its bottom right corner to twice its size.
- Shadow distance 0.15 in.
- 50 pixels is the most Shadow Settings allows.

## Results

Each row compares the last picture taken while moving with the sharp one.

- Largest colour difference is out of 255.
- Mean is over the page.
- Time is from that picture to the first sharp one.

| Case | Largest difference | Mean | Time |
| --- | --- | --- | --- |
| Blur 50 | 48 | 2.93 | 203 ms |
| Blur 25 | 56 | 1.52 | 199 ms |
| Oval custom shape, blur 50 | 63 | 2.37 | 226 ms |
| Turned 20 degrees, blur 50 | 51 | 2.73 | 203 ms |
| Dragged to half size, blur 50 | 56 | 0.35 | 161 ms |

- At half size the shadow is too narrow and too dark until the mouse is held still.
- After the sharp shadow came, letting go changed nothing more. No later picture differed by more than 2 steps.

## Pictures

Left: while moving. Right: held still.

- strongest-moving-and-still.jpg: blur 50.

![Blur 50, moving and held still](strongest-moving-and-still.jpg)

- half-oval-turned-moving-and-still.jpg: rows are blur 25, oval and turned.

![Blur 25, oval and turned, moving and held still](half-oval-turned-moving-and-still.jpg)

## What misled

- A first try asked for pictures from inside the mouse script. It took them too early, because the script is read ahead.
- Pictures are now taken by a loop beside the script.
- The raw pictures were 12 GB. They were deleted.

## State left behind

None.

## Not verified

- A physical screen and mouse, seen by a person.
- Captions and other text with a shadow.
- Side handles, which stretch one way only.
- Zooms other than Fit All.
- Other graphics cards, Windows and Mac.
